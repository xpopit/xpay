package main

import (
	"net/http"
	"net/http/httptest"
	"net/url"
	"regexp"
	"strings"
	"sync"
	"testing"
)

var pageToken = regexp.MustCompile(`name="token" value="([0-9a-f]{32})"`)

func postTransaction(t *testing.T, h http.Handler, form url.Values) *httptest.ResponseRecorder {
	t.Helper()
	req := httptest.NewRequest(http.MethodPost, "/transactions", strings.NewReader(form.Encode()))
	req.Header.Set("Content-Type", "application/x-www-form-urlencoded")
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	return rec
}

func getPage(t *testing.T, h http.Handler) string {
	t.Helper()
	req := httptest.NewRequest(http.MethodGet, "/", nil)
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("GET / = %d, want 200", rec.Code)
	}
	return rec.Body.String()
}

func tokenIn(t *testing.T, page string) string {
	t.Helper()
	m := pageToken.FindStringSubmatch(page)
	if m == nil {
		t.Fatal("no form token on the page")
	}
	return m[1]
}

// The sandbox's documented flow works end to end: deposit, an idempotent
// replay of the form token, a partial withdraw, a refused withdraw that leaves
// the balance alone, and rejected input.
func TestDepositWithdrawFlow(t *testing.T) {
	app := &sandbox{tokens: make(map[string]int)}
	h := app.handler()

	// Deposit 100.00.
	token := tokenIn(t, getPage(t, h))
	rec := postTransaction(t, h, url.Values{"token": {token}, "kind": {"deposit"}, "amount": {"100.00"}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?tx=1#tx-1") {
		t.Fatalf("deposit: %d %q", rec.Code, rec.Header().Get("Location"))
	}

	// The same token replayed with different values is the same transaction:
	// no second row, no withdrawal of 999.
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"999.00"}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?tx=1#tx-1") {
		t.Fatalf("replay: %d %q", rec.Code, rec.Header().Get("Location"))
	}
	if page := getPage(t, h); !strings.Contains(page, "฿100.00") || strings.Contains(page, "฿999.00") {
		t.Fatalf("replay changed the balance:\n%s", page)
	}

	// Partial withdraw of 25.50.
	token = tokenIn(t, getPage(t, h))
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"25.50"}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?tx=2#tx-2") {
		t.Fatalf("withdraw: %d %q", rec.Code, rec.Header().Get("Location"))
	}

	// 80.00 is more than the 74.50 left: the transaction is recorded as a
	// failure and the balance does not move.
	token = tokenIn(t, getPage(t, h))
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"80.00"}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?tx=3#tx-3") {
		t.Fatalf("overdraw: %d %q", rec.Code, rec.Header().Get("Location"))
	}
	page := getPage(t, h)
	if !strings.Contains(page, "฿74.50") {
		t.Fatalf("balance after refused withdraw:\n%s", page)
	}
	if !strings.Contains(page, "ยอดเงินไม่เพียงพอ") {
		t.Fatalf("refused withdraw not recorded:\n%s", page)
	}

	// Rejected input answers 422 and changes nothing.
	token = tokenIn(t, getPage(t, h))
	for name, form := range map[string]url.Values{
		"bad amount": {"token": {token}, "kind": {"deposit"}, "amount": {"abc"}},
		"bad kind":   {"token": {token}, "kind": {"transfer"}, "amount": {"1.00"}},
		"bad token":  {"token": {"not-a-token"}, "kind": {"deposit"}, "amount": {"1.00"}},
	} {
		if rec := postTransaction(t, h, form); rec.Code != http.StatusUnprocessableEntity {
			t.Errorf("%s: %d, want 422", name, rec.Code)
		}
	}
	if n := len(app.history); n != 3 {
		t.Errorf("history = %d rows, want 3", n)
	}
}

// Concurrent deposits with distinct tokens are serialized by the sandbox lock:
// every transaction lands exactly once and the balance is their sum.
func TestConcurrentDeposits(t *testing.T) {
	app := &sandbox{tokens: make(map[string]int)}
	h := app.handler()

	const workers = 8
	var wg sync.WaitGroup
	for i := 0; i < workers; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			token := make([]byte, 16)
			for j := range token {
				token[j] = byte(i + 1)
			}
			form := url.Values{"token": {hexToken(token)}, "kind": {"deposit"}, "amount": {"1.00"}}
			req := httptest.NewRequest(http.MethodPost, "/transactions", strings.NewReader(form.Encode()))
			req.Header.Set("Content-Type", "application/x-www-form-urlencoded")
			rec := httptest.NewRecorder()
			h.ServeHTTP(rec, req)
			if rec.Code != http.StatusSeeOther {
				t.Errorf("concurrent deposit: %d", rec.Code)
			}
		}()
	}
	wg.Wait()

	if app.balance != int64(workers)*100 {
		t.Errorf("balance = %d satang, want %d", app.balance, int64(workers)*100)
	}
	if n := len(app.history); n != workers {
		t.Errorf("history = %d rows, want %d", n, workers)
	}
}

func hexToken(b []byte) string {
	const hexdigits = "0123456789abcdef"
	out := make([]byte, len(b)*2)
	for i, v := range b {
		out[i*2] = hexdigits[v>>4]
		out[i*2+1] = hexdigits[v&0x0f]
	}
	return string(out)
}
