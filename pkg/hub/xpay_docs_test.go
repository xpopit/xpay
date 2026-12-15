package hub

import (
	"net/http"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/xpopit/xpay/internal/domains"
)

func TestAPIReferenceIsServedOnTheBaseHost(t *testing.T) {
	dir := t.TempDir()
	r := startApp(t, testConfig(t, "sqlite://"+dir+"/xpay.db", dir))
	waitReady(t, r)
	addr := r.app.Addr()

	code, page := fetch(t, addr, "/docs")
	if code != 200 {
		t.Fatalf("/docs: %d", code)
	}
	// The page is a Redoc shell: the operation and schema anchors moved into
	// the browser-rendered spec, so assert the shell instead.
	for _, want := range []string{"xPay API", "<redoc", `spec-url="/docs/openapi.yaml"`, "/assets/js/redoc.standalone.js", "/docs/openapi.yaml", "/theme/default/theme.css"} {
		if !strings.Contains(page, want) {
			t.Errorf("/docs lacks %q", want)
		}
	}
	// The connector capability matrix is server-rendered on the same page, so
	// it is readable without JavaScript; razorpay is registered in this binary.
	for _, want := range []string{`id="capability-matrix"`, "Capability matrix", "<th>Connector</th>", "<code>razorpay</code>"} {
		if !strings.Contains(page, want) {
			t.Errorf("/docs lacks the capability matrix element %q", want)
		}
	}
	// ... and has a stable URL of its own.
	code, matrix := fetch(t, addr, "/docs/capabilities")
	if code != 200 || !strings.Contains(matrix, "Capability matrix") {
		t.Errorf("/docs/capabilities: %d, matrix on page: %v", code, strings.Contains(matrix, "Capability matrix"))
	}
	// JavaScript comes only from self-hosted files, and nothing may point off-site.
	for _, tag := range regexp.MustCompile(`<script[^>]*>`).FindAllString(page, -1) {
		if !strings.Contains(tag, `src="/assets/`) {
			t.Errorf("inline or external script: %s", tag)
		}
	}
	if regexp.MustCompile(`(?i)(src|href|action)="https?://`).MatchString(page) {
		t.Error("/docs links something external")
	}

	spec, err := os.ReadFile("../../docs/openapi.yaml")
	if err != nil {
		t.Fatal(err)
	}
	resp, err := http.Get("http://" + addr + "/docs/openapi.yaml")
	if err != nil {
		t.Fatal(err)
	}
	defer resp.Body.Close()
	var sb strings.Builder
	buf := make([]byte, 4096)
	for {
		n, err := resp.Body.Read(buf)
		sb.Write(buf[:n])
		if err != nil {
			break
		}
	}
	if resp.StatusCode != 200 || sb.String() != string(spec) || !strings.Contains(resp.Header.Get("Content-Type"), "yaml") {
		t.Errorf("/docs/openapi.yaml: %d %q, %d bytes of %d", resp.StatusCode, resp.Header.Get("Content-Type"), sb.Len(), len(spec))
	}

	// Custom domains serve customer pages only, not the API reference.
	for _, p := range []string{"/docs", "/docs/capabilities", "/docs/openapi.yaml"} {
		if domains.IsCustomerRoute(p) {
			t.Errorf("%s must stay on the base host", p)
		}
	}
	shutdown(t, r)
}
