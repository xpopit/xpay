package config

import (
	"fmt"
	"os"
	"strings"

	"github.com/velixio/paymux/examples/payment-tester/internal/dotenv"
)

// Config is the payment-tester process settings.
type Config struct {
	Listen  string
	BaseURL string
	APIKey  string
	Public  string
}

// Load reads optional .env then process environment.
func Load() (Config, error) {
	_ = dotenv.Load(envFile())
	cfg := Config{
		Listen:  first("PAYMENT_TESTER_LISTEN", ":9090"),
		BaseURL: first("PAYMUX_URL", "XPAY_URL", "http://localhost:8080"),
		APIKey:  first("PAYMUX_API_KEY", "XPAY_API_KEY"),
		Public:  first("PAYMENT_TESTER_PUBLIC_URL", "http://127.0.0.1:9090"),
	}
	if strings.TrimSpace(cfg.APIKey) == "" {
		return Config{}, fmt.Errorf("set PAYMUX_API_KEY (test key pmx_test_sk_...)")
	}
	cfg.BaseURL = strings.TrimRight(cfg.BaseURL, "/")
	cfg.Public = strings.TrimRight(cfg.Public, "/")
	return cfg, nil
}

func envFile() string {
	if v := os.Getenv("PAYMENT_TESTER_ENV_FILE"); v != "" {
		return v
	}
	return ".env"
}

func first(keys ...string) string {
	for _, k := range keys {
		if v := strings.TrimSpace(os.Getenv(k)); v != "" {
			return v
		}
	}
	return ""
}
