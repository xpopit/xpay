package main

import (
	"bytes"
	"context"
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	_ "embed"
	"encoding/hex"
	"encoding/json"
	"errors"
	"html/template"
	"io"
	"log"
	"net/http"
	"net/url"
	"os"
	"regexp"
	"strconv"
	"strings"
	"time"
)

//go:embed index.html
var html string

var (
	page = template.Must(template.New("checkout").Funcs(template.FuncMap{
		"baht": func(amount int64) string {
			cents := strconv.FormatInt(amount%100+100, 10)
			return strconv.FormatInt(amount/100, 10) + "." + cents[1:]
		},
	}).Parse(html))
	amountPattern = regexp.MustCompile(`^[0-9]{1,5}(\.[0-9]{1,2})?$`)
	tokenPattern  = regexp.MustCompile(`^[a-f0-9]{32}$`)
	idPattern     = regexp.MustCompile(`^[A-Za-z0-9_-]{1,84}$`)
)

type payment struct {
	ID          string `json:"id"`
	LiveMode    bool   `json:"livemode"`
	Status      string `json:"status"`
	Currency    string `json:"currency"`
	Amount      int64  `json:"amount"`
	CheckoutURL string `json:"checkout_url"`
}

type app struct {
	api, checkoutOrigin, key string
	client                   *http.Client
}

type view struct {
	Token, Error, StatusURL string
	Payment                 *payment
}

func amount(input string) (int64, bool) {
	if !amountPattern.MatchString(input) {
		return 0, false
	}
	baht, fraction, _ := strings.Cut(input, ".")
	whole, _ := strconv.ParseInt(baht, 10, 64)
	cents, _ := strconv.ParseInt((fraction + "00")[:2], 10, 64)
	total := whole*100 + cents
	return total, total > 0
}

func (a app) signature(id string) string {
	mac := hmac.New(sha256.New, []byte(a.key))
	mac.Write([]byte("promptpay-checkout-status:" + id))
	return hex.EncodeToString(mac.Sum(nil))
}

func (a app) apiPayment(ctx context.Context, method, path, token string, body []byte) (payment, error) {
	var p payment
	req, err := http.NewRequestWithContext(ctx, method, a.api+path, bytes.NewReader(body))
	if err != nil {
		return p, err
	}
	// Paymux routes by public Host even when the API connection uses Docker DNS.
	public, _ := url.Parse(a.checkoutOrigin)
	req.Host = public.Host
	req.Header.Set("Authorization", "Bearer "+a.key)
	if method == http.MethodPost {
		req.Header.Set("Content-Type", "application/json")
		req.Header.Set("Idempotency-Key", "promptpay-checkout-"+token)
	}
	res, err := a.client.Do(req)
	if err != nil {
		return p, err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK && res.StatusCode != http.StatusCreated {
		log.Printf("Paymux API returned HTTP %d", res.StatusCode)
		return p, errors.New("paymux rejected payment request")
	}
	err = json.NewDecoder(io.LimitReader(res.Body, 1<<20)).Decode(&p)
	if err == nil && (p.LiveMode || !idPattern.MatchString(p.ID) || p.Currency != "THB" || p.Amount <= 0 || p.Status == "") {
		err = errors.New("invalid payment response")
	}
	return p, err
}

func render(w http.ResponseWriter, code int, v view) {
	var output bytes.Buffer
	if err := page.Execute(&output, v); err != nil {
		http.Error(w, "render failed", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.WriteHeader(code)
	_, _ = output.WriteTo(w)
}

func (a app) handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /{$}", func(w http.ResponseWriter, r *http.Request) {
		var token [16]byte
		rand.Read(token[:])
		render(w, http.StatusOK, view{Token: hex.EncodeToString(token[:])})
	})
	mux.HandleFunc("POST /payments", func(w http.ResponseWriter, r *http.Request) {
		r.Body = http.MaxBytesReader(w, r.Body, 4096)
		if err := r.ParseForm(); err != nil {
			http.Error(w, "invalid form", http.StatusBadRequest)
			return
		}
		token := r.PostForm.Get("token")
		if !tokenPattern.MatchString(token) {
			http.Error(w, "invalid form token", http.StatusBadRequest)
			return
		}
		total, valid := amount(strings.TrimSpace(r.PostForm.Get("amount")))
		if !valid {
			render(w, http.StatusUnprocessableEntity, view{Token: token, Error: "กรอกจำนวนเงิน 0.01–99,999.99 บาท ทศนิยมไม่เกิน 2 ตำแหน่ง"})
			return
		}
		body, _ := json.Marshal(map[string]any{
			"amount": total, "currency": "THB", "order_ref": "checkout-" + token,
			"description": "PromptPay test checkout", "allowed_connectors": []string{"promptpay"},
			"customer": map[string]any{
				"name": "Test Buyer", "email": "buyer@example.com",
				"billing": map[string]string{"country": "TH"},
			},
		})
		p, err := a.apiPayment(r.Context(), http.MethodPost, "/v1/payments", token, body)
		checkout, urlErr := url.Parse(p.CheckoutURL)
		if err != nil || urlErr != nil || checkout.User != nil || checkout.Scheme+"://"+checkout.Host != a.checkoutOrigin ||
			checkout.Path != "/pay/"+p.ID || checkout.Query().Get("t") == "" || p.Amount != total {
			render(w, http.StatusBadGateway, view{Token: token, Error: "เปิดหน้า QR ไม่สำเร็จ กรุณาลองส่งรายการเดิมอีกครั้ง"})
			return
		}
		statusURL := "/payments/" + p.ID + "?sig=" + a.signature(p.ID)
		render(w, http.StatusCreated, view{Payment: &p, StatusURL: statusURL})
	})
	mux.HandleFunc("GET /payments/{id}", func(w http.ResponseWriter, r *http.Request) {
		id := r.PathValue("id")
		if !idPattern.MatchString(id) || !hmac.Equal([]byte(r.URL.Query().Get("sig")), []byte(a.signature(id))) {
			http.NotFound(w, r)
			return
		}
		p, err := a.apiPayment(r.Context(), http.MethodGet, "/v1/payments/"+id, "", nil)
		statusURL := "/payments/" + id + "?sig=" + a.signature(id)
		if err != nil || p.ID != id {
			render(w, http.StatusBadGateway, view{StatusURL: statusURL, Error: "ดึงสถานะจาก Paymux Thai ไม่สำเร็จ"})
			return
		}
		p.CheckoutURL = ""
		render(w, http.StatusOK, view{Payment: &p, StatusURL: statusURL})
	})
	protected := http.NewCrossOriginProtection().Handler(mux)
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", "no-store")
		w.Header().Set("Referrer-Policy", "no-referrer")
		w.Header().Set("X-Content-Type-Options", "nosniff")
		w.Header().Set("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'")
		protected.ServeHTTP(w, r)
	})
}

func origin(raw string) (string, bool) {
	raw = strings.TrimSuffix(raw, "/")
	u, err := url.Parse(raw)
	return raw, err == nil && u.Host != "" && u.User == nil && u.Path == "" &&
		!u.ForceQuery && u.RawQuery == "" && u.Fragment == "" && (u.Scheme == "https" || u.Scheme == "http")
}

func main() {
	api, apiOK := origin(os.Getenv("PAYMUX_API_ORIGIN"))
	checkout, checkoutOK := origin(os.Getenv("PAYMUX_CHECKOUT_ORIGIN"))
	rawKey, err := os.ReadFile(os.Getenv("PAYMUX_TEST_KEY_FILE"))
	key := strings.TrimSpace(string(rawKey))
	if !apiOK || !checkoutOK || err != nil || !strings.HasPrefix(key, "pmx_test_sk_") {
		log.Fatal("set PAYMUX_API_ORIGIN, PAYMUX_CHECKOUT_ORIGIN and PAYMUX_TEST_KEY_FILE for Paymux test mode")
	}
	a := app{api: api, checkoutOrigin: checkout, key: key, client: &http.Client{
		Timeout:       10 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
	listen := os.Getenv("CHECKOUT_LISTEN")
	if listen == "" {
		listen = "127.0.0.1:8061"
	}
	server := &http.Server{Addr: listen, Handler: a.handler(), ReadHeaderTimeout: 5 * time.Second, IdleTimeout: 30 * time.Second}
	log.Printf("PromptPay test checkout on %s", listen)
	log.Fatal(server.ListenAndServe())
}
