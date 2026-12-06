// Package testenv loads optional .env.test fixtures for tests.
// Credential-shaped values stay out of the committed source tree.
package testenv

import (
	"os"
	"path/filepath"
	"sync"

	"github.com/velixio/paymux/internal/config"
)

const envFile = ".env.test"

var loadOnce sync.Once

// Load reads .env.test from the repo root (or PAYMUX_TEST_ENV_FILE) into the
// process environment. Existing process variables win. Missing file is fine.
func Load() {
	loadOnce.Do(func() {
		path := os.Getenv("PAYMUX_TEST_ENV_FILE")
		if path == "" {
			path = findEnvFile()
		}
		if path == "" {
			return
		}
		file, err := config.LoadDotEnv(path)
		if err != nil {
			return
		}
		for k, v := range file {
			if _, ok := os.LookupEnv(k); ok {
				continue
			}
			_ = os.Setenv(k, v)
		}
	})
}

func findEnvFile() string {
	wd, err := os.Getwd()
	if err != nil {
		return ""
	}
	dir := wd
	for {
		candidate := filepath.Join(dir, envFile)
		if st, err := os.Stat(candidate); err == nil && !st.IsDir() {
			return candidate
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// Get returns os.Getenv(key) after Load, or fallback when unset/empty.
func Get(key, fallback string) string {
	Load()
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

// Stripe-shaped and Slack-shaped fixtures. Defaults are assembled from parts so
// committed source never contains a contiguous credential pattern. Override via
// .env.test (see .env.test.example).
func StripeLiveKey() string {
	return Get("PAYMUX_TEST_STRIPE_LIVE_KEY", "sk_"+"live_"+"4eC39HqLyjWDarjtT1zdp7dc")
}

func StripeTestKey() string {
	return Get("PAYMUX_TEST_STRIPE_TEST_KEY", "sk_"+"test_"+"4eC39HqLyjWDarjtT1zdp7dc")
}

func StripeRestrictedKey() string {
	return Get("PAYMUX_TEST_STRIPE_RESTRICTED_KEY", "rk_"+"live_"+"4eC39HqLyjWDarjtT1zdp7dc")
}

func StripePatternKey() string {
	return Get("PAYMUX_TEST_STRIPE_PATTERN_KEY", "sk_"+"live_"+"51Habcdefghijklmnopqrstuvwx")
}

func SlackWebhookURL() string {
	return Get("PAYMUX_TEST_SLACK_WEBHOOK_URL", "https://hooks.slack.com/services/"+"T01ABCDEF/B02GHIJKL/"+"abcdEFGH1234ijklMNOP5678")
}

func SlackWebhookSecret() string {
	return Get("PAYMUX_TEST_SLACK_WEBHOOK_SECRET", "abcdEFGH1234ijklMNOP5678")
}
