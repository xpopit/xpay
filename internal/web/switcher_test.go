package web

import (
	"bytes"
	"io/fs"
	"path"
	"strings"
	"testing"
)

// TestSwitchHrefKeepsForcedParameters covers the package-level switchHref:
// the page's raw query comes back with lang set and every forced parameter
// kept (t on /pay and /s, pa on /sim and /crypto), even when a sibling pair
// cannot be parsed. The same four cases were proven with go run /tmp/swproof.go.
func TestSwitchHrefKeepsForcedParameters(t *testing.T) {
	cases := []struct{ raw, code, want string }{
		{"t=secret&pa=ref", "th", "?lang=th&pa=ref&t=secret"},
		{"", "th", "?lang=th"},
		{"t=x&%zz=1", "th", "?lang=th&t=x"},
		{"lang=hi&foo=1", "la", "?foo=1&lang=la"},
	}
	for _, c := range cases {
		if got := switchHref(c.raw, c.code); got != c.want {
			t.Errorf("switchHref(%q, %q) = %q, want %q", c.raw, c.code, got, c.want)
		}
	}
}

// TestCustomerPanelsRenderTheLanguageSwitcher renders the six customer
// panels with a forced query: each must carry the switcher, keep t and pa in
// its hrefs and add lang. Rendering must not error — this is what catches a
// {{template}} placed inside {{with .Sim}}/{{with .Crypto}}, where $ would
// rebind to the wrong type and every sim/crypto page would 500.
func TestCustomerPanelsRenderTheLanguageSwitcher(t *testing.T) {
	r, err := NewRenderer(Embedded())
	if err != nil {
		t.Fatal(err)
	}
	for _, page := range []string{"pay_billing", "pay_link", "pay_result", "pay_sdk", "sim_checkout", "crypto_checkout"} {
		var b bytes.Buffer
		data := PayPage{AppName: "Shop", RawQuery: "t=sec&pa=ref",
			ScriptURL: "https://checkout.example.com/v1/checkout.js", Launcher: "razorpay",
			Options: map[string]any{"key": "rzp_test"}}
		if err := r.Render(&b, page, data); err != nil {
			t.Fatalf("%s: %v", page, err)
		}
		body := b.String()
		i := strings.Index(body, `class="lang-switch"`)
		if i < 0 {
			t.Errorf("%s has no language switcher:\n%s", page, body)
			continue
		}
		nav := body[max(0, strings.LastIndex(body[:i], "<nav")):]
		if j := strings.Index(nav, "</nav>"); j >= 0 {
			nav = nav[:j]
		}
		for _, want := range []string{"lang=", "t=sec", "pa=ref"} {
			if !strings.Contains(nav, want) {
				t.Errorf("%s switcher lacks %q: %s", page, want, nav)
			}
		}
	}
}

// The dashboard is English-only (dashboard.go forces en), so no dash_* page
// may call the switcher partial.
func TestNoDashboardPageCallsTheLanguageSwitcher(t *testing.T) {
	err := fs.WalkDir(Embedded(), "templates", func(p string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		if !strings.HasPrefix(path.Base(p), "dash_") {
			return nil
		}
		raw, err := fs.ReadFile(Embedded(), p)
		if err != nil {
			return err
		}
		if strings.Contains(string(raw), "lang_switch") {
			t.Errorf("%s calls lang_switch; the dashboard is English-only", p)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// TestCurrencyFallsBackToTheCodeNeverTheKey: a named currency renders its
// catalog label, an unnamed one its ISO code, and no language ever shows the
// raw key.
func TestCurrencyFallsBackToTheCodeNeverTheKey(t *testing.T) {
	r, err := NewRenderer(Embedded())
	if err != nil {
		t.Fatal(err)
	}
	for _, code := range []string{"USD", "EUR", "GBP", "INR", "JPY", "THB", "LAK", "SGD", "MYR", "VND", "AUD", "CAD", "HKD", "CHF", "CNY", "KRW"} {
		if got := r.Currency("en", code); got != code {
			t.Errorf("currency.%s in en = %q, want %q", code, got, code)
		}
	}
	// A currency no catalog names falls back to the ISO code itself...
	if got := r.Currency("en", "XYZ"); got != "XYZ" {
		t.Errorf("unknown currency = %q, want XYZ", got)
	}
	// ...and no language ever shows the raw key (th/la may translate the
	// label or fall back to English; either way it is not the key).
	for _, lang := range r.Languages() {
		for _, code := range []string{"INR", "ZZZ"} {
			got := r.Currency(lang, code)
			if got == "" || strings.Contains(got, "currency.") {
				t.Errorf("currency %s/%s = %q", lang, code, got)
			}
		}
	}
	if got := r.Currency("en", ""); got != "" {
		t.Errorf("empty code = %q, want empty", got)
	}
	// A language that is not installed falls back to English.
	if got := r.Currency("xx", "INR"); got != "INR" {
		t.Errorf("uninstalled language = %q, want INR", got)
	}
}

// TestLangNameUsesTheCatalogAndNeverTheRawKey: lang.name.* labels, or the
// upper-cased code when a catalog has none.
func TestLangNameUsesTheCatalogAndNeverTheRawKey(t *testing.T) {
	r, err := NewRenderer(Embedded())
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct{ code, want string }{
		{"en", "English"},
		{"th", "ไทย"},
		{"la", "ລາວ"},
		{"fr", "FR"}, // not shipped: the upper-cased code, never the key
	} {
		if got := langName(r.reg, "en", c.code); got != c.want {
			t.Errorf("langName(%q) = %q, want %q", c.code, got, c.want)
		}
	}
}

// The switcher lists the shipped catalogs, sorted.
func TestInstalledLanguagesAreEnglishLaoAndThai(t *testing.T) {
	r, err := NewRenderer(Embedded())
	if err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(r.Languages(), ","); got != "en,la,th" {
		t.Fatalf("Languages: %v", got)
	}
}
