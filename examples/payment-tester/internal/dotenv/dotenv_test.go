package dotenv

import (
	"os"
	"path/filepath"
	"testing"
)

func TestLoadSetsMissingOnly(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, ".env")
	if err := os.WriteFile(path, []byte("PAYMENT_TESTER_LISTEN=:9111\nEXISTING=from-file\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	t.Setenv("EXISTING", "from-process")
	t.Setenv("PAYMENT_TESTER_LISTEN", "")
	_ = os.Unsetenv("PAYMENT_TESTER_LISTEN")
	if err := Load(path); err != nil {
		t.Fatal(err)
	}
	if got := os.Getenv("PAYMENT_TESTER_LISTEN"); got != ":9111" {
		t.Fatalf("listen=%q", got)
	}
	if got := os.Getenv("EXISTING"); got != "from-process" {
		t.Fatalf("existing=%q", got)
	}
}
