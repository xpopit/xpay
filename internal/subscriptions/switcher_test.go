package subscriptions_test

import (
	"net/url"
	"strings"
	"testing"

	"github.com/velixio/paymux/internal/store"
	"github.com/velixio/paymux/internal/store/storetest"
	"github.com/velixio/paymux/internal/subscriptions"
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
	return body[start : i+end+len("</nav>")]
}

// TestResultPageSwitcherKeepsTheToken covers the ServeHosted population
// point: a result page of /s/{id}?t=… must keep t in its switcher hrefs
// (losing it would 404 the next language).
func TestResultPageSwitcherKeepsTheToken(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		e := newEnv(t, db, t0)
		srv := hostedServer(e)
		c := e.mustCreate(nil)
		u, _ := url.Parse(c.CheckoutURL)
		target := srv.URL + u.RequestURI()
		e.activateMandate(c)
		_, body, _ := fetch(t, target)
		nav := switcherNav(t, body)
		want := "t=" + url.QueryEscape(u.Query().Get("t"))
		if !strings.Contains(nav, want) {
			t.Errorf("switcher dropped %q: %s", want, nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}

// TestBillingPageSwitcherKeepsTheToken covers the renderBilling population
// point: the billing form of /s/{id}?t=… must keep t too.
func TestBillingPageSwitcherKeepsTheToken(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		e := newEnv(t, db, t0)
		srv := billingServer(e)
		c := e.mustCreate(func(i *subscriptions.CreateInput) { i.Customer = noBilling })
		u, _ := url.Parse(c.CheckoutURL)
		target := srv.URL + u.RequestURI()
		p := doPage(t, "GET", target, nil)
		if p.status != 200 {
			t.Fatalf("billing page: %d %s", p.status, p.body)
		}
		nav := switcherNav(t, p.body)
		want := "t=" + url.QueryEscape(u.Query().Get("t"))
		if !strings.Contains(nav, want) {
			t.Errorf("switcher dropped %q: %s", want, nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}
