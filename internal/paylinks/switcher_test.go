package paylinks_test

import (
	"strings"
	"testing"

	"github.com/velixio/paymux/internal/store"
	"github.com/velixio/paymux/internal/store/storetest"
)

// switcherNav returns the rendered language-switcher <nav> of a page body.
func switcherNav(t *testing.T, body string) string {
	t.Helper()
	const marker = `class="lang-switch"`
	i := strings.Index(body, marker)
	if i < 0 {
		t.Fatalf("no language switcher in page:\n%s", body)
	}
	start := strings.LastIndex(body[:i], "<nav")
	end := strings.Index(body[i:], "</nav>")
	if start < 0 || end < 0 {
		t.Fatalf("malformed language switcher:\n%s", body)
	}
	return body[start : i+end+len("</nav")]
}

// TestLinkPageSwitcherKeepsTheQuery proves the h.write() population point at
// the HTTP level: a link page opened with its own query (?utm=…) must carry
// that query over to every language link, or the switcher would silently
// drop campaign parameters (the link's slug lives in the path, so a lost
// query does not 404 here — this guards the population point itself).
func TestLinkPageSwitcherKeepsTheQuery(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		h := newHosted(t, db)
		l := h.create(nil)
		r := h.do(h.browser(), "GET", "/l/"+l.Slug+"?utm=x", "", nil)
		if r.status != 200 {
			t.Fatalf("link page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		if !strings.Contains(nav, "utm=x") {
			t.Errorf("switcher dropped utm=x: %s", nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}
