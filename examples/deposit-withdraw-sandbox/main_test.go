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

func getPage(t *testing.T, h http.Handler, account string) string {
	t.Helper()
	req := httptest.NewRequest(http.MethodGet, "/?account="+account, nil)
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("GET /?account=%s = %d, want 200", account, rec.Code)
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

// The sandbox's documented flow works end to end for one tenant: deposit, an
// idempotent replay of the form token, a partial withdraw, a refused withdraw
// that leaves the balance alone, and rejected input.
func TestDepositWithdrawFlow(t *testing.T) {
	app := newSandbox()
	h := app.handler()
	const account = "uat01"

	// Deposit 100.00.
	token := tokenIn(t, getPage(t, h, account))
	rec := postTransaction(t, h, url.Values{"token": {token}, "kind": {"deposit"}, "amount": {"100.00"}, "account": {account}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?account=uat01&tx=1#tx-1") {
		t.Fatalf("deposit: %d %q", rec.Code, rec.Header().Get("Location"))
	}

	// The same token replayed with different values is the same transaction:
	// no second row, no withdrawal of 999.
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"999.00"}, "account": {account}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?account=uat01&tx=1#tx-1") {
		t.Fatalf("replay: %d %q", rec.Code, rec.Header().Get("Location"))
	}
	if page := getPage(t, h, account); !strings.Contains(page, "฿100.00") || strings.Contains(page, "฿999.00") {
		t.Fatalf("replay changed the balance:\n%s", page)
	}

	// Partial withdraw of 25.50.
	token = tokenIn(t, getPage(t, h, account))
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"25.50"}, "account": {account}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?account=uat01&tx=2#tx-2") {
		t.Fatalf("withdraw: %d %q", rec.Code, rec.Header().Get("Location"))
	}

	// 80.00 is more than the 74.50 left: the transaction is recorded as a
	// failure and the balance does not move.
	token = tokenIn(t, getPage(t, h, account))
	rec = postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"80.00"}, "account": {account}})
	if rec.Code != http.StatusSeeOther || !strings.HasSuffix(rec.Header().Get("Location"), "/?account=uat01&tx=3#tx-3") {
		t.Fatalf("overdraw: %d %q", rec.Code, rec.Header().Get("Location"))
	}
	page := getPage(t, h, account)
	if !strings.Contains(page, "฿74.50") {
		t.Fatalf("balance after refused withdraw:\n%s", page)
	}
	if !strings.Contains(page, "ยอดเงินไม่เพียงพอ") {
		t.Fatalf("refused withdraw not recorded:\n%s", page)
	}

	// Rejected input answers 422 and changes nothing.
	token = tokenIn(t, getPage(t, h, account))
	for name, form := range map[string]url.Values{
		"bad amount": {"token": {token}, "kind": {"deposit"}, "amount": {"abc"}, "account": {account}},
		"bad kind":   {"token": {token}, "kind": {"transfer"}, "amount": {"1.00"}, "account": {account}},
		"bad token":  {"token": {"not-a-token"}, "kind": {"deposit"}, "amount": {"1.00"}, "account": {account}},
	} {
		if rec := postTransaction(t, h, form); rec.Code != http.StatusUnprocessableEntity {
			t.Errorf("%s: %d, want 422", name, rec.Code)
		}
	}
	if n := len(app.wallets[account].history); n != 3 {
		t.Errorf("history = %d rows, want 3", n)
	}
}

// Concurrent deposits with distinct tokens are serialized by the sandbox lock:
// every transaction lands exactly once and the balance is their sum.
func TestConcurrentDeposits(t *testing.T) {
	app := newSandbox()
	h := app.handler()
	const account = "uat01"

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
			form := url.Values{"token": {hexToken(token)}, "kind": {"deposit"}, "amount": {"1.00"}, "account": {account}}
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

	w := app.wallets[account]
	if w.balance != int64(workers)*100 {
		t.Errorf("balance = %d satang, want %d", w.balance, int64(workers)*100)
	}
	if n := len(w.history); n != workers {
		t.Errorf("history = %d rows, want %d", n, workers)
	}
}

// Each tenant's wallet is isolated: balances, histories and failures never
// leak across uat01 and uat02, and a form token issued for one tenant cannot
// move another tenant's money.
func TestTenantIsolation(t *testing.T) {
	app := newSandbox()
	h := app.handler()

	// Seed both wallets.
	token01 := tokenIn(t, getPage(t, h, "uat01"))
	if rec := postTransaction(t, h, url.Values{"token": {token01}, "kind": {"deposit"}, "amount": {"100.00"}, "account": {"uat01"}}); rec.Code != http.StatusSeeOther {
		t.Fatalf("uat01 deposit: %d", rec.Code)
	}
	token := tokenIn(t, getPage(t, h, "uat02"))
	if rec := postTransaction(t, h, url.Values{"token": {token}, "kind": {"deposit"}, "amount": {"50.00"}, "account": {"uat02"}}); rec.Code != http.StatusSeeOther {
		t.Fatalf("uat02 deposit: %d", rec.Code)
	}

	// The already-used uat01 token replayed against uat02 must not move
	// uat02's money (idempotent replay of uat01's original transaction).
	if rec := postTransaction(t, h, url.Values{"token": {token01}, "kind": {"deposit"}, "amount": {"999.00"}, "account": {"uat02"}}); rec.Code != http.StatusSeeOther {
		t.Fatalf("cross-tenant replay: %d", rec.Code)
	}
	if bal := app.wallets["uat02"].balance; bal != 5000 {
		t.Fatalf("uat02 balance after cross-tenant replay = %d satang, want 5000", bal)
	}

	// uat02 overdraws (recorded failure, balance untouched); uat01 then
	// withdraws successfully — neither wallet sees the other's numbers.
	token = tokenIn(t, getPage(t, h, "uat02"))
	if rec := postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"70.00"}, "account": {"uat02"}}); rec.Code != http.StatusSeeOther {
		t.Fatalf("uat02 overdraw: %d", rec.Code)
	}
	token = tokenIn(t, getPage(t, h, "uat01"))
	if rec := postTransaction(t, h, url.Values{"token": {token}, "kind": {"withdraw"}, "amount": {"70.00"}, "account": {"uat01"}}); rec.Code != http.StatusSeeOther {
		t.Fatalf("uat01 withdraw: %d", rec.Code)
	}

	if bal := app.wallets["uat01"].balance; bal != 3000 {
		t.Errorf("uat01 balance = %d satang, want 3000", bal)
	}
	if bal := app.wallets["uat02"].balance; bal != 5000 {
		t.Errorf("uat02 balance = %d satang, want 5000", bal)
	}
	if n := len(app.wallets["uat01"].history); n != 2 {
		t.Errorf("uat01 history = %d rows, want 2", n)
	}
	if n := len(app.wallets["uat02"].history); n != 2 {
		t.Errorf("uat02 history = %d rows, want 2", n)
	}

	page01 := getPage(t, h, "uat01")
	if !strings.Contains(page01, "฿30.00") || strings.Contains(page01, "ยอดเงินไม่เพียงพอ") {
		t.Errorf("uat01 page leaks the other tenant's failure or balance:\n%s", page01)
	}
	page02 := getPage(t, h, "uat02")
	if !strings.Contains(page02, "฿50.00") || !strings.Contains(page02, "ยอดเงินไม่เพียงพอ") {
		t.Errorf("uat02 page missing its own state:\n%s", page02)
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
