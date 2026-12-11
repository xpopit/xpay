package apidocs_test

import (
	"encoding/json"
	"os"
	"sort"
	"strings"
	"testing"
)

// Every redoc.* label the page ships must exist verbatim in the vendored
// bundle: docs-lang.js translates by exact match, so a string that drifts out
// of redoc.standalone.js would silently stop being translated. This guards
// upgrades of the bundle (the plan shipped 18 such keys).
func TestRedocUIStringsExistInTheVendoredBundle(t *testing.T) {
	raw, err := os.ReadFile("../../web/i18n/en.json")
	if err != nil {
		t.Fatal(err)
	}
	var cat map[string]string
	if err := json.Unmarshal(raw, &cat); err != nil {
		t.Fatal(err)
	}
	bundle, err := os.ReadFile("../../web/static/js/redoc.standalone.js")
	if err != nil {
		t.Fatal(err)
	}
	keys := make([]string, 0, len(cat))
	for k := range cat {
		if strings.HasPrefix(k, "redoc.") {
			keys = append(keys, k)
		}
	}
	sort.Strings(keys)
	if len(keys) < 18 {
		t.Errorf("expected at least the 18 planned redoc.* keys, got %d", len(keys))
	}
	for _, k := range keys {
		if !strings.Contains(string(bundle), cat[k]) {
			t.Errorf("%s: %q is not in web/static/js/redoc.standalone.js", k, cat[k])
		}
	}
}
