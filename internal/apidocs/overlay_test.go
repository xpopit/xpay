package apidocs_test

import (
	"strings"
	"testing"
	"testing/fstest"

	"github.com/velixio/paymux/docs"
	"github.com/velixio/paymux/internal/apidocs"
)

// overlaySpec is a small document with both map nodes and an array (the
// parameters list) so pointers of both shapes can be exercised.
const overlaySpec = `openapi: 3.1.0
info:
  title: T
  version: "1"
  summary: Shared summary
paths:
  /v1/things:
    get:
      operationId: listThings
      summary: List things
      parameters:
        - name: limit
          in: query
          description: How many
          schema: { type: integer, minimum: 1 }
      responses:
        "200":
          description: ok
components:
  schemas:
    Thing:
      type: object
      description: A thing
      properties:
        name: { type: string, description: Its name }
`

func overlayFS(files map[string]string) fstest.MapFS {
	fsys := fstest.MapFS{}
	for name, body := range files {
		fsys[name] = &fstest.MapFile{Data: []byte(body)}
	}
	return fsys
}

func mustLoadOverlays(t *testing.T, spec string, fsys fstest.MapFS) map[string][]byte {
	t.Helper()
	out, err := apidocs.LoadOverlays([]byte(spec), fsys)
	if err != nil {
		t.Fatal(err)
	}
	return out
}

// A pointer addresses a mapping key or an array index; both must be applied
// and the result must still parse as the same API.
func TestLoadOverlaysAppliesMapAndArrayPointers(t *testing.T) {
	out := mustLoadOverlays(t, overlaySpec, overlayFS(map[string]string{
		"i18n/core-th.json": `{"/info/summary": "สรุป", "/paths/~1v1~1things/get/parameters/0/description": "จำนวน"}`,
	}))
	got, ok := out["th"]
	if !ok {
		t.Fatal("no th overlay")
	}
	s := string(got)
	if s == overlaySpec {
		t.Error("the translated spec is byte-identical to the raw one")
	}
	for _, want := range []string{"สรุป", "จำนวน"} {
		if !strings.Contains(s, want) {
			t.Errorf("translated spec lacks %q", want)
		}
	}
	if strings.Contains(s, "Shared summary") || strings.Contains(s, "How many") {
		t.Error("the original strings survived the overlay")
	}
	if _, err := apidocs.Parse(got); err != nil {
		t.Errorf("translated spec no longer parses: %v", err)
	}
}

// One language merges the three shards; pointers may not repeat across them.
func TestLoadOverlaysMergesTheThreeShards(t *testing.T) {
	out := mustLoadOverlays(t, overlaySpec, overlayFS(map[string]string{
		"i18n/core-xx.json":    `{"/info/summary": "Alpha"}`,
		"i18n/subs-xx.json":    `{"/paths/~1v1~1things/get/summary": "Beta"}`,
		"i18n/billing-xx.json": `{"/components/schemas/Thing/description": "Gamma"}`,
	}))
	s := string(out["xx"])
	// The values are plain scalars after the re-marshal, so look for the words.
	for _, want := range []string{"Alpha", "Beta", "Gamma"} {
		if !strings.Contains(s, want) {
			t.Errorf("merged spec lacks %s", want)
		}
	}
}

func TestLoadOverlaysRejectsADuplicatePointerAcrossShards(t *testing.T) {
	_, err := apidocs.LoadOverlays([]byte(overlaySpec), overlayFS(map[string]string{
		"i18n/core-xx.json": `{"/info/summary": "Alpha"}`,
		"i18n/subs-xx.json": `{"/info/summary": "B"}`,
	}))
	if err == nil || !strings.Contains(err.Error(), "/info/summary") {
		t.Fatalf("duplicate pointer: %v", err)
	}
}

func TestLoadOverlaysRejectsPointersThatAreNotExistingStrings(t *testing.T) {
	cases := map[string]string{
		"unknown":          `{"/info/nope": "A"}`,
		"not string":       `{"/paths/~1v1~1things/get/parameters/0/schema/minimum": "A"}`,
		"not a leaf":       `{"/components/schemas/Thing": "A"}`,
		"bad index":        `{"/paths/~1v1~1things/get/parameters/x/description": "A"}`,
		"over index":       `{"/paths/~1v1~1things/get/parameters/9/description": "A"}`,
		"through scalar":   `{"/info/title/inner": "A"}`,
		"no leading slash": `{"info/summary": "A"}`,
	}
	for name, body := range cases {
		if _, err := apidocs.LoadOverlays([]byte(overlaySpec), overlayFS(map[string]string{"i18n/core-xx.json": body})); err == nil {
			t.Errorf("%s: accepted", name)
		}
	}
}

func TestLoadOverlaysRejectsBrokenFiles(t *testing.T) {
	cases := map[string]map[string]string{
		"bad json":      {"i18n/core-xx.json": `{not json`},
		"wrong ext":     {"i18n/core-x.txt": `{"a":"b"}`},
		"unknown shard": {"i18n/extra-x.json": `{"a":"b"}`},
		"bad lang":      {"i18n/core-TH.json": `{"a":"b"}`},
		"no lang":       {"i18n/core-.json": `{"a":"b"}`},
	}
	for name, files := range cases {
		if _, err := apidocs.LoadOverlays([]byte(overlaySpec), overlayFS(files)); err == nil {
			t.Errorf("%s: accepted", name)
		}
	}
}

// A language whose files are all empty must be left out so Raw serves the raw
// bytes for it; a nil filesystem means no overlays at all.
func TestLoadOverlaysLeavesEmptyOrNilOut(t *testing.T) {
	out := mustLoadOverlays(t, overlaySpec, overlayFS(map[string]string{
		"i18n/core-xx.json": `{}`,
		"i18n/subs-xx.json": `{}`,
	}))
	if _, ok := out["xx"]; ok {
		t.Error("an empty language must not get an entry")
	}
	out, err := apidocs.LoadOverlays([]byte(overlaySpec), nil)
	if err != nil || len(out) != 0 {
		t.Errorf("nil fs: %v %v", out, err)
	}
	out, err = apidocs.LoadOverlays([]byte(overlaySpec), overlayFS(map[string]string{"readme.txt": "hi"}))
	if err != nil || len(out) != 0 {
		t.Errorf("no i18n dir: %v %v", out, err)
	}
}

// The wiring end to end: NewHandler loads the overlay, Raw serves the
// translated bytes for an installed language and the raw bytes otherwise.
// "en" is always installed, so this does not depend on optional catalogs.
func TestHandlerServesTheOverlayThroughRaw(t *testing.T) {
	h, err := apidocs.NewHandler(apidocs.Options{
		Spec:     []byte(overlaySpec),
		Renderer: renderer(t),
		Overlay:  overlayFS(map[string]string{"i18n/core-en.json": `{"/info/summary": "Overridden"}`}),
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := get(h.Raw, "GET", "/docs/openapi.yaml").Body.String(); got != overlaySpec {
		t.Error("without ?lang= the raw spec must be byte-identical")
	}
	rec := get(h.Raw, "GET", "/docs/openapi.yaml?lang=en")
	if rec.Body.String() == overlaySpec || !strings.Contains(rec.Body.String(), "Overridden") {
		t.Errorf("?lang=en should serve the overlay, got %d", rec.Code)
	}
	if got := get(h.Raw, "GET", "/docs/openapi.yaml?lang=zz").Body.String(); got != overlaySpec {
		t.Error("an unknown language must be served the raw spec")
	}
}

// The shards this repository ships must load against the real spec: Thai has
// at least one real pointer (so production is not inert), Lao is still empty
// so it is served raw, and the translated Thai document still parses.
func TestShippedOverlayFilesLoad(t *testing.T) {
	spec := realSpec(t)
	out, err := apidocs.LoadOverlays(spec, docs.OverlayFS)
	if err != nil {
		t.Fatal(err)
	}
	th, ok := out["th"]
	if !ok {
		t.Fatal("the shipped core-th.json produced no Thai overlay")
	}
	if string(th) == string(spec) {
		t.Error("the Thai overlay is byte-identical to the raw spec")
	}
	if !strings.Contains(string(th), "ดึงรายการชำระเงิน") {
		t.Error("the Thai overlay lacks its translated summary")
	}
	if _, err := apidocs.Parse(th); err != nil {
		t.Errorf("the translated spec no longer parses: %v", err)
	}
	if _, ok := out["la"]; ok {
		t.Error("Lao ships empty shards only and must be served raw")
	}
}
