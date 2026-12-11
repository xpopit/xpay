package main

import (
	"bytes"
	"crypto/rand"
	_ "embed"
	"flag"
	"fmt"
	"html/template"
	"log"
	"net"
	"net/http"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync"
	"time"
)

//go:embed index.html
var page string

const maxBalance = 100_000_000 // satang

// tenants are the UAT accounts; each one owns an isolated in-memory wallet,
// the way a multi-tenant SaaS keeps every customer's money separate.
var tenants = []string{
	"uat01", "uat02", "uat03", "uat04", "uat05",
	"uat06", "uat07", "uat08", "uat09", "uat10",
}

var (
	amountPattern  = regexp.MustCompile(`^[0-9]{1,7}(\.[0-9]{1,2})?$`)
	tokenPattern   = regexp.MustCompile(`^[0-9a-f]{32}$`)
	accountPattern = regexp.MustCompile(`^uat[0-9]{2}$`)
	view           = template.Must(template.New("sandbox").Funcs(template.FuncMap{"money": money}).Parse(page))
)

type transaction struct {
	ID      int
	Kind    string
	Amount  int64
	Balance int64
	Failure string
}

// wallet is one tenant's money: balance, history and form-token replay log
// are scoped to the account and never shared with another tenant.
type wallet struct {
	balance int64
	history []transaction
}

type tokenEntry struct {
	account string
	txID    int
}

type sandbox struct {
	mu      sync.Mutex
	wallets map[string]*wallet
	tokens  map[string]tokenEntry
}

func newSandbox() *sandbox {
	s := &sandbox{
		wallets: make(map[string]*wallet, len(tenants)),
		tokens:  make(map[string]tokenEntry),
	}
	for _, id := range tenants {
		s.wallets[id] = &wallet{}
	}
	return s
}

func (s *sandbox) walletLocked(account string) *wallet {
	w, ok := s.wallets[account]
	if !ok {
		w = &wallet{}
		s.wallets[account] = w
	}
	return w
}

func (s *sandbox) submit(account, token, kind string, amount int64) (int, bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if entry, exists := s.tokens[token]; exists {
		return entry.txID, true
	}
	w := s.walletLocked(account)
	if len(w.history) == 1000 {
		return 0, false
	}
	entry := transaction{ID: len(w.history) + 1, Kind: kind, Amount: amount}
	switch {
	case kind == "withdraw" && amount > w.balance:
		entry.Failure = "ยอดเงินไม่เพียงพอ"
	case kind == "deposit" && amount > maxBalance-w.balance:
		entry.Failure = "ยอดเงินเกินวงเงินทดสอบ"
	case kind == "withdraw":
		w.balance -= amount
	default:
		w.balance += amount
	}
	entry.Balance = w.balance
	w.history = append(w.history, entry)
	s.tokens[token] = tokenEntry{account: account, txID: entry.ID}
	return entry.ID, true
}

func parseAmount(input string) (int64, bool) {
	if !amountPattern.MatchString(input) {
		return 0, false
	}
	whole, fraction, _ := strings.Cut(input, ".")
	baht, _ := strconv.ParseInt(whole, 10, 64)
	satang, _ := strconv.ParseInt((fraction + "00")[:2], 10, 64)
	amount := baht*100 + satang
	return amount, amount > 0 && amount <= maxBalance
}

func money(satang int64) string {
	return fmt.Sprintf("%d.%02d", satang/100, satang%100)
}

// resolveAccount maps a request to a tenant account: an explicit valid value
// wins, anything else falls back to the first tenant so the page always opens.
func resolveAccount(candidate string) string {
	if accountPattern.MatchString(candidate) && slices.Contains(tenants, candidate) {
		return candidate
	}
	return tenants[0]
}

func (s *sandbox) render(w http.ResponseWriter, status int, account, message, amount, kind string, current int) {
	s.mu.Lock()
	wallet := s.walletLocked(account)
	balance, history := wallet.balance, slices.Clone(wallet.history)
	s.mu.Unlock()
	slices.Reverse(history)
	var output bytes.Buffer
	var token [16]byte
	rand.Read(token[:])
	err := view.Execute(&output, struct {
		Balance             int64
		History             []transaction
		Accounts            []string
		Account             string
		Error, Amount, Kind string
		Token               string
		Current             int
	}{balance, history, tenants, account, message, amount, kind, fmt.Sprintf("%x", token), current})
	if err != nil {
		log.Print(err)
		http.Error(w, "render failed", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.WriteHeader(status)
	_, _ = output.WriteTo(w)
}

func (s *sandbox) handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /{$}", func(w http.ResponseWriter, r *http.Request) {
		account := resolveAccount(r.URL.Query().Get("account"))
		current, _ := strconv.Atoi(r.URL.Query().Get("tx"))
		s.render(w, http.StatusOK, account, "", "", "deposit", current)
	})
	mux.HandleFunc("POST /transactions", func(w http.ResponseWriter, r *http.Request) {
		r.Body = http.MaxBytesReader(w, r.Body, 4096)
		if err := r.ParseForm(); err != nil {
			s.render(w, http.StatusBadRequest, tenants[0], "อ่านข้อมูลรายการไม่ได้", "", "deposit", 0)
			return
		}
		token, kind := r.PostForm.Get("token"), r.PostForm.Get("kind")
		account := resolveAccount(r.PostForm.Get("account"))
		input := strings.TrimSpace(r.PostForm.Get("amount"))
		amount, valid := parseAmount(input)
		if !tokenPattern.MatchString(token) || (kind != "deposit" && kind != "withdraw") || !valid {
			s.render(w, http.StatusUnprocessableEntity, account, "กรุณาเลือกประเภทรายการและกรอกจำนวนเงิน 0.01–1,000,000 บาท (ทศนิยมไม่เกิน 2 ตำแหน่ง)", input, kind, 0)
			return
		}
		id, accepted := s.submit(account, token, kind, amount)
		if !accepted {
			s.render(w, http.StatusConflict, account, "ครบ 1,000 รายการแล้ว เริ่มแอปใหม่เพื่อทดสอบต่อ", input, kind, 0)
			return
		}
		http.Redirect(w, r, fmt.Sprintf("/?account=%s&tx=%d#tx-%d", account, id, id), http.StatusSeeOther)
	})
	protected := http.NewCrossOriginProtection().Handler(mux)
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", "no-store")
		w.Header().Set("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'")
		w.Header().Set("X-Content-Type-Options", "nosniff")
		protected.ServeHTTP(w, r)
	})
}

func main() {
	host := flag.String("host", "127.0.0.1", "test server bind address")
	port := flag.Int("port", 8060, "local test server port")
	flag.Parse()
	listener, err := net.Listen("tcp4", net.JoinHostPort(*host, strconv.Itoa(*port)))
	if err != nil {
		log.Fatal(err)
	}
	app := newSandbox()
	server := &http.Server{Handler: app.handler(), ReadHeaderTimeout: 5 * time.Second, IdleTimeout: 30 * time.Second}
	log.Printf("Deposit/withdraw sandbox (multi-tenant: %s) at http://%s", strings.Join(tenants, ","), listener.Addr())
	log.Fatal(server.Serve(listener))
}
