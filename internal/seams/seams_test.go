package seams

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const fixMod = "example.com/fix"

func check(t *testing.T, dir string) []Violation {
	t.Helper()
	v, err := Check("testdata/"+dir, fixMod)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func wantOne(t *testing.T, v []Violation, rule string) Violation {
	t.Helper()
	if len(v) != 1 || v[0].Rule != rule {
		t.Fatalf("want one %s violation, got %+v", rule, v)
	}
	return v[0]
}

func TestCleanFixture(t *testing.T) {
	if v := check(t, "clean"); len(v) != 0 {
		t.Fatalf("unexpected: %+v", v)
	}
}

func TestSQLLeak(t *testing.T) { wantOne(t, check(t, "sqlleak"), "sql-outside-store") }

func TestPgxLeak(t *testing.T) { wantOne(t, check(t, "pgxleak"), "sql-outside-store") }

func TestConnectorLeak(t *testing.T) {
	v := wantOne(t, check(t, "connleak"), "connector-imports")
	if !strings.Contains(v.Detail, "example.com/fix/internal/store") {
		t.Fatalf("detail does not name the import: %q", v.Detail)
	}
}

func TestSettingsLeak(t *testing.T) {
	v := wantOne(t, check(t, "settingsleak"), "settings-via-resolver")
	if v.File != "internal/api/a.go" {
		t.Fatalf("wrong file: %+v", v)
	}
}

func TestFatMain(t *testing.T) { wantOne(t, check(t, "fatmain"), "thin-main") }

func TestRepoHasNoViolations(t *testing.T) {
	v, err := Check("../..", "github.com/velixio/paymux")
	if err != nil {
		t.Fatal(err)
	}
	if len(v) != 0 {
		t.Fatalf("violations: %+v", v)
	}
}

func TestCheckStopsAtNestedModule(t *testing.T) {
	root := t.TempDir()
	nested := filepath.Join(root, "nested")
	if err := os.Mkdir(nested, 0o755); err != nil {
		t.Fatal(err)
	}
	files := map[string]string{
		filepath.Join(root, "go.mod"):   "module example.com/root\n",
		filepath.Join(nested, "go.mod"): "module example.com/nested\n",
		filepath.Join(nested, "db.go"):  "package nested\nimport \"database/sql\"\n",
	}
	for path, data := range files {
		if err := os.WriteFile(path, []byte(data), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	violations, err := Check(root, "example.com/root")
	if err != nil || len(violations) != 0 {
		t.Fatalf("parent scan: violations=%+v, err=%v", violations, err)
	}
	violations, err = Check(nested, "example.com/nested")
	if err != nil {
		t.Fatal(err)
	}
	wantOne(t, violations, "sql-outside-store")
}
