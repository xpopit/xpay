package apidocs_test

import (
	"encoding/json"
	"io/fs"
	"net/http"
	"net/http/httptest"
	"os"
	"regexp"
	"sort"
	"strings"
	"testing"

	"go.yaml.in/yaml/v3"

	"github.com/xpopit/xpay/docs"
	"github.com/xpopit/xpay/internal/apidocs"
	"github.com/xpopit/xpay/internal/web"
)

func realSpec(t *testing.T) []byte {
	t.Helper()
	raw, err := os.ReadFile("../../docs/openapi.yaml")
	if err != nil {
		t.Fatal(err)
	}
	return raw
}

func renderer(t *testing.T) *web.Renderer {
	t.Helper()
	r, err := web.NewThemedRenderer(web.ThemedOptions{Base: web.Embedded(), Themes: web.NewThemes(web.Bundled(), ""), Recheck: -1})
	if err != nil {
		t.Fatal(err)
	}
	return r
}

func newHandler(t *testing.T, spec []byte) *apidocs.Handler {
	t.Helper()
	h, err := apidocs.NewHandler(apidocs.Options{Spec: spec, Renderer: renderer(t)})
	if err != nil {
		t.Fatal(err)
	}
	return h
}

func get(h http.HandlerFunc, method, path string) *httptest.ResponseRecorder {
	rec := httptest.NewRecorder()
	h(rec, httptest.NewRequest(method, path, nil))
	return rec
}

// The page itself is a thin shell around the vendored Redoc bundle; the spec
// travels over /docs/openapi.yaml instead of being rendered server-side.
func TestTheReferencePageHostsTheVendoredRedoc(t *testing.T) {
	rec := get(newHandler(t, realSpec(t)).Page, "GET", "/docs")
	body := rec.Body.String()
	if rec.Code != 200 || !strings.HasPrefix(rec.Header().Get("Content-Type"), "text/html") {
		t.Fatalf("%d %s", rec.Code, rec.Header().Get("Content-Type"))
	}
	for _, want := range []string{"<redoc", `spec-url="/docs/openapi.yaml"`, `disable-telemetry="true"`, "/assets/js/redoc.standalone.js"} {
		if !strings.Contains(body, want) {
			t.Errorf("the page lacks %q", want)
		}
	}
	for _, bad := range []string{"cdn.redoc.ly", "cdn.jsdelivr"} {
		if strings.Contains(body, bad) {
			t.Errorf("the page points at %s; the bundle is self-hosted", bad)
		}
	}
	// The bundle itself must be embedded: go:embed's directory pattern would
	// not notice the file going missing, only a read would. 2,331,869 bytes
	// is redoc@3.3.0's redoc.standalone.js (see NOTICE-redoc.md).
	if b, err := fs.ReadFile(web.Embedded(), "static/js/redoc.standalone.js"); err != nil || len(b) != 2331869 {
		t.Errorf("vendored bundle: %d bytes, %v", len(b), err)
	}
}

// The reference page carries the connector capability matrix as server-rendered
// HTML, so a reader (or a search for "capability matrix") finds it without
// running the Redoc bundle.
func TestTheReferencePageCarriesTheCapabilityMatrix(t *testing.T) {
	rec := get(newHandler(t, realSpec(t)).Page, "GET", "/docs")
	body := rec.Body.String()
	for _, want := range []string{`id="capability-matrix"`, "Capability matrix", "<th>Connector</th>", "<th>Refunds</th>", "<th>Fee lines</th>"} {
		if !strings.Contains(body, want) {
			t.Errorf("the page lacks %q", want)
		}
	}
}

// Redoc renders in the browser now, so completeness is asserted against the
// model Parse builds (what the page is derived from) and the spec itself,
// not against server-rendered markup.
func TestEveryEndpointParameterAndSchemaOfTheRealSpecIsCovered(t *testing.T) {
	spec := realSpec(t)
	doc, err := apidocs.Parse(spec)
	if err != nil {
		t.Fatal(err)
	}
	page := doc.Page()
	if page.Title == "" || page.Version == "" {
		t.Error("the model should carry the API's title and version")
	}

	opsByID := map[string]apidocs.OpDoc{}
	ops := 0
	for _, g := range page.Groups {
		for _, op := range g.Ops {
			ops++
			opsByID[op.ID] = op
		}
	}
	if ops < 20 {
		t.Errorf("only %d operations in the model", ops)
	}

	var y struct {
		Info       struct{ Title, Version string }
		Paths      map[string]map[string]yaml.Node
		Components struct {
			Schemas map[string]any
		}
	}
	if err := yaml.Unmarshal(spec, &y); err != nil {
		t.Fatal(err)
	}
	for path, methods := range y.Paths {
		for method, node := range methods {
			var op struct {
				OperationID string `yaml:"operationId"`
				Summary     string
				Parameters  []struct {
					Name string
					Ref  string `yaml:"$ref"`
				}
				Responses map[string]any
			}
			if err := node.Decode(&op); err != nil {
				continue // path-level keys such as parameters
			}
			if op.OperationID == "" {
				continue
			}
			model, ok := opsByID[op.OperationID]
			if !ok {
				t.Errorf("%s %s: operation %s is missing from the model", method, path, op.OperationID)
				continue
			}
			if model.Method != strings.ToUpper(method) || model.Path != path || model.Summary != op.Summary {
				t.Errorf("%s %s: model disagrees: %s %s %q", method, path, model.Method, model.Path, model.Summary)
			}
			for _, p := range op.Parameters {
				if p.Name == "" {
					continue
				}
				found := false
				for _, mp := range model.Params {
					if mp.Name == p.Name {
						found = true
						break
					}
				}
				if !found {
					t.Errorf("%s %s: parameter %s is not documented", method, path, p.Name)
				}
			}
			for status := range op.Responses {
				found := false
				for _, mr := range model.Responses {
					if mr.Status == status {
						found = true
						break
					}
				}
				if !found {
					t.Errorf("%s %s: response %s is not documented", method, path, status)
				}
			}
		}
	}

	schemas := map[string]apidocs.SchemaDoc{}
	for _, s := range page.Schemas {
		schemas[s.Name] = s
	}
	var names []string
	for name := range y.Components.Schemas {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		s, ok := schemas[name]
		if !ok {
			t.Errorf("schema %s has no section", name)
			continue
		}
		if s.Anchor != "schema-"+name {
			t.Errorf("schema %s has anchor %q", name, s.Anchor)
		}
	}
	if len(names) < 10 {
		t.Errorf("schemas: %v", names)
	}

	// Payment links, the newest feature, are documented with examples: the
	// operation and its path live in the model, the example strings in the
	// spec (Redoc shows them client-side).
	if link, ok := opsByID["createPaymentLink"]; !ok || !strings.Contains(link.Path, "/v1/payment_links") {
		t.Error("createPaymentLink on /v1/payment_links is not in the model")
	}
	for _, want := range []string{"single_use", "plink_"} {
		if !strings.Contains(string(spec), want) {
			t.Errorf("spec lacks %q", want)
		}
	}
}

func TestPageIsSelfContained(t *testing.T) {
	body := get(newHandler(t, realSpec(t)).Page, "GET", "/docs").Body.String()
	// JavaScript comes only from self-hosted files under /assets/; an inline
	// script would be blocked by our own CSP anyway.
	for _, tag := range regexp.MustCompile(`<script[^>]*>`).FindAllString(body, -1) {
		if !strings.Contains(tag, `src="/assets/`) {
			t.Errorf("inline or external script: %s", tag)
		}
	}
	ext := regexp.MustCompile(`(?i)(src|href|action)="https?://`)
	if m := ext.FindString(body); m != "" {
		t.Errorf("the page loads or links something external: %s", m)
	}
	if !strings.Contains(body, `href="/assets/css/app.css"`) || !strings.Contains(body, `href="/assets/css/docs.css"`) {
		t.Error("the page should use the shared layout and its own stylesheet")
	}
	if !strings.Contains(body, `href="/theme/default/theme.css`) {
		t.Error("the page should be themed")
	}
}

func TestTextIsEscapedAndSimpleMarkdownIsRendered(t *testing.T) {
	spec := `openapi: 3.1.0
info:
  title: "<b>Evil</b> API"
  version: "1"
  description: |
    First paragraph with **bold**, ` + "`code`" + ` and <script>alert(1)</script>.

    - one <i>item</i>
    - two
paths:
  /v1/things:
    get:
      operationId: listThings
      summary: List <things>
      description: 'A "quoted" & <raw> description'
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: { $ref: "#/components/schemas/Thing" }
components:
  schemas:
    Thing:
      type: object
      properties:
        name: { type: string, description: "<img src=x onerror=alert(1)>" }
`
	// (a) What the server still renders — the header title — goes through
	// html/template, so markup in the spec cannot become markup in the page.
	body := get(newHandler(t, []byte(spec)).Page, "GET", "/docs").Body.String()
	if !strings.Contains(body, "&lt;b&gt;Evil&lt;/b&gt; API") {
		t.Error("the page should carry the escaped title")
	}
	for _, bad := range []string{"<b>Evil", "<script>alert"} {
		if strings.Contains(body, bad) {
			t.Errorf("unescaped markup %q reached the page", bad)
		}
	}
	// (b) The model keeps the raw values raw and escapes markdown on the way
	// in; Redoc renders these fields in the browser from the spec.
	doc, err := apidocs.Parse([]byte(spec))
	if err != nil {
		t.Fatal(err)
	}
	page := doc.Page()
	if page.Title != `<b>Evil</b> API` {
		t.Errorf("model title is %q", page.Title)
	}
	intro := string(page.Intro)
	for _, want := range []string{"<strong>bold</strong>", "<code>code</code>", "&lt;script&gt;alert(1)&lt;/script&gt;",
		"<li>one &lt;i&gt;item&lt;/i&gt;</li>", "<li>two</li>"} {
		if !strings.Contains(intro, want) {
			t.Errorf("model intro lacks %q", want)
		}
	}
	summary := ""
	for _, g := range page.Groups {
		for _, op := range g.Ops {
			if op.ID == "listThings" {
				summary = op.Summary
			}
		}
	}
	if summary != "List <things>" {
		t.Errorf("model summary is %q", summary)
	}
	// (c) Retired from the page body: Redoc renders the operation summary,
	// descriptions and schema property text in the browser now, so their
	// escaping moved to the client (accepted risk of the Redoc migration —
	// coverage deliberately relocated here, not dropped).
	for _, retired := range []string{"List &lt;things&gt;", "&lt;img src=x onerror=alert(1)&gt;", "&lt;raw&gt;", "<i>item", "<things>"} {
		if strings.Contains(body, retired) {
			t.Errorf("%q is no longer server-rendered but reached the page", retired)
		}
	}
	// (d) ?lang= goes through the HasLang allow-list; the raw value is never
	// reflected into the page.
	for _, q := range []string{"/docs?lang=xyzzy", "/docs?lang=%3Cscript%3Ealert(1)%3C/script%3E"} {
		b := get(newHandler(t, []byte(spec)).Page, "GET", q).Body.String()
		if strings.Contains(b, "xyzzy") || strings.Contains(b, "alert(1)") {
			t.Errorf("%s: the raw ?lang= value reached the page", q)
		}
	}
}

func TestExamplesAreValidJSONBuiltFromTheSchemas(t *testing.T) {
	doc, err := apidocs.Parse(realSpec(t))
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"CreatePaymentRequest", "Payment", "PaymentLink", "CreatePaymentLinkRequest", "SubscriptionList", "CreatedSubscription", "Invoice"} {
		ex, err := doc.ExampleJSON(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		var v map[string]any
		if err := json.Unmarshal([]byte(ex), &v); err != nil {
			t.Fatalf("%s: example is not JSON: %v\n%s", name, err, ex)
		}
		if len(v) == 0 {
			t.Errorf("%s: empty example", name)
		}
	}
	ex, _ := doc.ExampleJSON("PaymentLink")
	var link map[string]any
	_ = json.Unmarshal([]byte(ex), &link)
	if link["object"] != "payment_link" || link["currency"] == nil || !strings.HasPrefix(link["id"].(string), "plink_") && link["id"] == "" {
		t.Errorf("PaymentLink example %s", ex)
	}
	if _, err := doc.ExampleJSON("NoSuchSchema"); err == nil {
		t.Error("unknown schema should be an error")
	}
	// allOf is merged.
	ex, _ = doc.ExampleJSON("CreatedSubscription")
	if !strings.Contains(ex, "checkout_url") || !strings.Contains(ex, "billing_mode") {
		t.Errorf("allOf not merged: %s", ex)
	}
}

func TestRecursiveSchemasTerminate(t *testing.T) {
	spec := `openapi: 3.1.0
info: { title: T, version: "1" }
paths:
  /v1/tree:
    get:
      operationId: getTree
      summary: Tree
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: { $ref: "#/components/schemas/Node" }
components:
  schemas:
    Node:
      type: object
      properties:
        name: { type: string }
        children:
          type: array
          items: { $ref: "#/components/schemas/Node" }
        parent: { $ref: "#/components/schemas/Node" }
`
	rec := get(newHandler(t, []byte(spec)).Page, "GET", "/docs")
	if rec.Code != 200 {
		t.Fatalf("%d", rec.Code)
	}
	// The recursive schema is in the parsed model; Redoc walks the $ref loop
	// in the browser (client-side termination is checked by hand).
	doc, err := apidocs.Parse([]byte(spec))
	if err != nil {
		t.Fatal(err)
	}
	found := false
	for _, s := range doc.Page().Schemas {
		if s.Name == "Node" {
			found = true
		}
	}
	if !found {
		t.Error("schema Node must be in the parsed spec")
	}
}

func TestBadSpecsAreRejectedAtStartup(t *testing.T) {
	for name, spec := range map[string]string{"not yaml": "a: [", "no paths": "openapi: 3.1.0\ninfo: {title: T, version: '1'}\n", "empty": ""} {
		if _, err := apidocs.NewHandler(apidocs.Options{Spec: []byte(spec), Renderer: renderer(t)}); err == nil {
			t.Errorf("%s: accepted", name)
		}
	}
	// A broken overlay fails the same way: the spec is trusted content, so a
	// translation that cannot be applied must not boot.
	for name, files := range map[string]map[string]string{
		"bad overlay json": {"i18n/core-en.json": `{oops`},
		"unknown pointer":  {"i18n/core-en.json": `{"/nothing": "x"}`},
		"bad filename":     {"i18n/junk.json": `{}`},
		"non-string":       {"i18n/core-en.json": `{"/paths/~1v1~1payments/get/parameters/0/schema/minimum": "x"}`},
	} {
		fsys := overlayFS(files) // helper from overlay_test.go, same package
		if _, err := apidocs.NewHandler(apidocs.Options{Spec: realSpec(t), Renderer: renderer(t), Overlay: fsys}); err == nil {
			t.Errorf("%s: accepted", name)
		}
	}
}

func TestRawSpecAndRouting(t *testing.T) {
	spec := realSpec(t)
	h, err := apidocs.NewHandler(apidocs.Options{Spec: spec, Renderer: renderer(t), Overlay: docs.OverlayFS})
	if err != nil {
		t.Fatal(err)
	}
	rec := get(h.Raw, "GET", "/docs/openapi.yaml")
	if rec.Code != 200 || rec.Body.String() != string(spec) || !strings.Contains(rec.Header().Get("Content-Type"), "yaml") ||
		rec.Header().Get("X-Content-Type-Options") != "nosniff" {
		t.Fatalf("raw: %d %v", rec.Code, rec.Header())
	}
	if rec := get(h.Raw, "HEAD", "/docs/openapi.yaml"); rec.Code != 200 || rec.Body.Len() != 0 {
		t.Errorf("HEAD: %d %d", rec.Code, rec.Body.Len())
	}
	for _, m := range []string{"POST", "PUT", "DELETE"} {
		if rec := get(h.Page, m, "/docs"); rec.Code != http.StatusMethodNotAllowed {
			t.Errorf("%s /docs: %d", m, rec.Code)
		}
	}
	page := get(h.Page, "GET", "/docs")
	csp := page.Header().Get("Content-Security-Policy")
	if page.Header().Get("X-Content-Type-Options") != "nosniff" || page.Header().Get("X-Frame-Options") != "DENY" ||
		!strings.Contains(csp, "default-src 'self'") || !strings.Contains(csp, "style-src 'self' 'unsafe-inline'") {
		t.Errorf("headers %v", page.Header())
	}
	// The page is built once per theme and language and reused.
	if page.Body.String() != get(h.Page, "GET", "/docs").Body.String() {
		t.Error("the reference changed between requests")
	}

	// Languages: Lao ships empty shards and an unknown language has no
	// overlay at all, so both are served the raw bytes.
	if la := get(h.Raw, "GET", "/docs/openapi.yaml?lang=la"); la.Body.String() != string(spec) {
		t.Error("Lao ships empty shards: the raw spec must be byte-identical")
	}
	if zz := get(h.Raw, "GET", "/docs/openapi.yaml?lang=zz"); zz.Body.String() != string(spec) {
		t.Error("an unknown language must be served the raw spec")
	}

	// Thai carries a real overlay (docs/i18n/core-th.json); without the th
	// catalog installed there is no ?lang=th to test.
	if !renderer(t).HasLang("th") {
		t.Skip("web/i18n/th.json is not installed")
	}
	th := get(h.Raw, "GET", "/docs/openapi.yaml?lang=th")
	if th.Body.String() == string(spec) {
		t.Error("?lang=th should serve the translated spec")
	}
	if !strings.Contains(th.Body.String(), "ดึงรายการชำระเงิน") {
		t.Error("the Thai spec lacks the translation from docs/i18n/core-th.json")
	}
	pth := get(h.Page, "GET", "/docs?lang=th")
	if !strings.Contains(pth.Body.String(), `spec-url="/docs/openapi.yaml?lang=th"`) ||
		!strings.Contains(pth.Body.String(), `<html lang="th">`) {
		t.Error("?lang=th must set the spec-url and <html lang> to Thai")
	}
	// The Redoc label catalog is only rendered for non-English pages.
	if !strings.Contains(pth.Body.String(), `id="redoc-i18n"`) {
		t.Error("the ?lang=th page should carry the redoc label catalog")
	}
}
