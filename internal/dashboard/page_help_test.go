package dashboard

import (
	"strings"
	"testing"

	"github.com/xpopit/xpay/internal/store"
	"github.com/xpopit/xpay/internal/store/storetest"
)

// Phase 11 HELP-02: console pages carry a contextual help link built from
// Options.DocsBaseURL (XPAY_DOCS_BASE_URL) — absolute, never hardcoded.
func TestPageHelpLinks(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		e := newEnv(t, db, func(o *Options) {
			o.DocsBaseURL = "http://docs.example:8051"
		})
		_, secret := e.seedUser("help-admin@example.com", "admin", true)
		e.login(e.c, "help-admin@example.com", secret)

		for _, tc := range []struct{ path, slug string }{
			{"/dashboard/payments", "th-console"},
			{"/dashboard/providers", "th-providers"},
			{"/dashboard/apps", "th-apps"},
			{"/dashboard/settings", "th-settings"},
		} {
			r, body := e.get(e.c, tc.path)
			if r.StatusCode != 200 {
				t.Fatalf("%s: %d", tc.path, r.StatusCode)
			}
			want := `href="http://docs.example:8051/docs/` + tc.slug + `"`
			if !strings.Contains(body, want) {
				t.Errorf("%s: missing %s", tc.path, want)
			}
			if !strings.Contains(body, "คู่มือสำหรับหน้านี้") {
				t.Errorf("%s: missing fixed help label", tc.path)
			}
		}
	})
}

// With no DocsBaseURL configured the link still resolves relative to the hub
// root (tests and bare deployments must not render an empty href).
func TestPageHelpDefaultBase(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		e := newEnv(t, db)
		_, secret := e.seedUser("help-default@example.com", "admin", true)
		e.login(e.c, "help-default@example.com", secret)

		r, body := e.get(e.c, "/dashboard/payments")
		if r.StatusCode != 200 {
			t.Fatalf("payments: %d", r.StatusCode)
		}
		if !strings.Contains(body, `href="/docs/th-console"`) {
			t.Error("default base should render a root-relative help href")
		}
	})
}
