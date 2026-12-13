package config

import "testing"

// Phase 11 HELP-02: XPAY_DOCS_BASE_URL is the home-site origin for
// contextual help links; unset means the local home site (Makefile 8051).
func TestDocsBaseURL(t *testing.T) {
	c, err := Load(base())
	if err != nil || c.DocsBaseURL != "http://127.0.0.1:8051" {
		t.Fatalf("unset default: %q %v", c.DocsBaseURL, err)
	}
	c, err = Load(base("XPAY_DOCS_BASE_URL", "https://docs.example.com/"))
	if err != nil || c.DocsBaseURL != "https://docs.example.com" {
		t.Fatalf("set with trailing slash: %q %v", c.DocsBaseURL, err)
	}
	for _, u := range []string{"ftp://docs.example.com", "docs.example.com", "http://"} {
		if _, err := Load(base("XPAY_DOCS_BASE_URL", u)); err == nil {
			t.Errorf("invalid %q accepted", u)
		}
	}
}
