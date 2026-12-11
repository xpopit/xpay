package paypage_test

import (
	"net/url"
	"strings"
	"testing"

	"github.com/velixio/paymux/internal/core"
	"github.com/velixio/paymux/pkg/connector"
)

// switcherNav returns the rendered language-switcher <nav> of a page body.
// The switcher is the only place that rebuilds the query, so assertions go
// against it and not against the whole body (a form action carries t too).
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

// TestBillingPageSwitcherKeepsTheClientSecret: /pay/{id}?t=… renders the
// billing form; its switcher hrefs must keep t (losing it would 404 on the
// next language).
func TestBillingPageSwitcherKeepsTheClientSecret(t *testing.T) {
	each(t, func(t *testing.T, e *env) {
		c := e.inrPayment(50000)
		r := e.do("GET", c.path(), "", nil)
		if r.status != 200 {
			t.Fatalf("billing page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		want := "t=" + url.QueryEscape(c.secret)
		if !strings.Contains(nav, want) {
			t.Errorf("switcher dropped %q: %s", want, nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}

// TestResultPageSwitcherKeepsTheClientSecret: the result page of a finished
// payment is rendered through the same h.page helper.
func TestResultPageSwitcherKeepsTheClientSecret(t *testing.T) {
	each(t, func(t *testing.T, e *env) {
		c := e.canceled("app_2")
		r := e.do("GET", c.path(), "", nil)
		if r.status != 200 {
			t.Fatalf("result page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		want := "t=" + url.QueryEscape(c.secret)
		if !strings.Contains(nav, want) {
			t.Errorf("switcher dropped %q: %s", want, nav)
		}
	})
}

// TestSDKPageSwitcherKeepsTheClientSecret: the SDK page goes through the
// same h.page helper and route as billing; a fixture exists, so it is
// covered directly.
func TestSDKPageSwitcherKeepsTheClientSecret(t *testing.T) {
	each(t, func(t *testing.T, e *env) {
		e.fake.Locked(func() {
			e.fake.CheckoutFn = func(connector.CheckoutRequest) (connector.CheckoutResult, error) {
				return connector.CheckoutResult{ProviderOrderID: "o", NextAction: connector.NextAction{Kind: connector.ActionSDK,
					ScriptURL: "https://checkout.example.com/v1/checkout.js", Options: map[string]any{"key": "rzp_test"}}}, nil
			}
		})
		c := e.create(core.CreatePaymentInput{})
		r := e.do("GET", c.path(), "", nil)
		if r.status != 200 || !strings.Contains(r.body, "checkout.example.com") {
			t.Fatalf("sdk page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		want := "t=" + url.QueryEscape(c.secret)
		if !strings.Contains(nav, want) {
			t.Errorf("switcher dropped %q: %s", want, nav)
		}
	})
}

// TestSimulatorSwitcherKeepsTheAccountParameter: /sim/{ref}?pa=… would 404
// without pa, so the switcher must carry it over to every language.
func TestSimulatorSwitcherKeepsTheAccountParameter(t *testing.T) {
	each(t, func(t *testing.T, e *env) {
		simEnv(t, e)
		path, _, pa, _ := openSim(t, e)
		r := e.do("GET", path, "", nil)
		if r.status != 200 {
			t.Fatalf("sim page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		if !strings.Contains(nav, "pa="+pa) {
			t.Errorf("switcher dropped pa=%s: %s", pa, nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}

// TestCryptoSwitcherKeepsTheAccountParameter: /crypto/{ref}?pa=… likewise.
func TestCryptoSwitcherKeepsTheAccountParameter(t *testing.T) {
	each(t, func(t *testing.T, e *env) {
		path, _, pa, _ := cryptoEnv(t, e)
		r := e.do("GET", path, "", nil)
		if r.status != 200 {
			t.Fatalf("crypto page: %d %s", r.status, r.body)
		}
		nav := switcherNav(t, r.body)
		if !strings.Contains(nav, "pa="+pa) {
			t.Errorf("switcher dropped pa=%s: %s", pa, nav)
		}
		if !strings.Contains(nav, "lang=") {
			t.Errorf("switcher has no lang: %s", nav)
		}
	})
}
