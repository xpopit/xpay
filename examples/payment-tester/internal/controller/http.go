package controller

import (
	"encoding/json"
	"net/http"
	"net/url"
	"strconv"
	"strings"

	"github.com/velixio/paymux/examples/payment-tester/internal/model"
	"github.com/velixio/paymux/examples/payment-tester/internal/service"
	"github.com/velixio/paymux/examples/payment-tester/internal/view"
)

// HTTP is the web/API controller for the payment tester.
type HTTP struct {
	Payments *service.Payments
}

// Handler mounts all routes.
func (c *HTTP) Handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /{$}", c.home)
	mux.HandleFunc("POST /pay", c.create)
	mux.HandleFunc("GET /payments", c.list)
	mux.HandleFunc("GET /payments/{id}", c.show)
	mux.HandleFunc("POST /payments/{id}/refund", c.refund)
	mux.HandleFunc("GET /return", c.returnFromCheckout)
	mux.HandleFunc("GET /api/payments/{id}", c.apiShow)
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok"))
	})
	return mux
}

func (c *HTTP) home(w http.ResponseWriter, r *http.Request) {
	c.render(w, "home.html", view.Page{
		Title: "สร้าง payment",
		Form: model.CreateForm{
			Amount: 49900, Currency: "INR", Description: "Payment tester order",
			Name: "Test Buyer", Email: "buyer@example.com", StateCode: "29", Country: "IN",
		},
	})
}

func (c *HTTP) create(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseForm(); err != nil {
		c.render(w, "home.html", view.Page{Title: "สร้าง payment", Error: err.Error()})
		return
	}
	amount, _ := strconv.ParseInt(r.FormValue("amount"), 10, 64)
	form := model.CreateForm{
		Amount:      amount,
		Currency:    r.FormValue("currency"),
		OrderRef:    r.FormValue("order_ref"),
		Description: r.FormValue("description"),
		Name:        r.FormValue("name"),
		Email:       r.FormValue("email"),
		StateCode:   r.FormValue("state_code"),
		Country:     r.FormValue("country"),
	}
	payment, err := c.Payments.Create(r.Context(), form)
	if err != nil {
		c.render(w, "home.html", view.Page{Title: "สร้าง payment", Error: err.Error(), Form: form})
		return
	}
	if payment.CheckoutURL != "" {
		http.Redirect(w, r, payment.CheckoutURL, http.StatusSeeOther)
		return
	}
	http.Redirect(w, r, "/payments/"+payment.ID, http.StatusSeeOther)
}

func (c *HTTP) list(w http.ResponseWriter, r *http.Request) {
	items, err := c.Payments.List(r.Context(), 20)
	page := view.Page{Title: "รายการ payments", Payments: items}
	if err != nil {
		page.Error = err.Error()
	}
	c.render(w, "list.html", page)
}

func (c *HTTP) show(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	payment, err := c.Payments.Get(r.Context(), id)
	page := view.Page{Title: id, Payment: payment}
	if err != nil {
		page.Error = err.Error()
	}
	if flash := r.URL.Query().Get("flash"); flash != "" {
		page.Flash = flash
	}
	c.render(w, "payment.html", page)
}

func (c *HTTP) refund(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if err := r.ParseForm(); err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}
	amount, _ := strconv.ParseInt(r.FormValue("amount"), 10, 64)
	refundID, err := c.Payments.Refund(r.Context(), id, model.RefundForm{
		Amount: amount,
		Reason: r.FormValue("reason"),
	})
	if err != nil {
		payment, _ := c.Payments.Get(r.Context(), id)
		c.render(w, "payment.html", view.Page{Title: id, Payment: payment, Error: err.Error()})
		return
	}
	http.Redirect(w, r, "/payments/"+id+"?flash="+url.QueryEscape("refund created: "+refundID), http.StatusSeeOther)
}

func (c *HTTP) returnFromCheckout(w http.ResponseWriter, r *http.Request) {
	q := model.ReturnQuery{
		PaymentID: firstNonEmpty(r.URL.Query().Get("payment_id"), r.URL.Query().Get("id")),
		Status:    r.URL.Query().Get("status"),
	}
	page := view.Page{Title: "กลับจาก checkout", Return: q}
	if q.PaymentID != "" {
		if payment, err := c.Payments.Get(r.Context(), q.PaymentID); err != nil {
			page.Error = err.Error()
		} else {
			page.Payment = payment
		}
	}
	c.render(w, "return.html", page)
}

func (c *HTTP) apiShow(w http.ResponseWriter, r *http.Request) {
	payment, err := c.Payments.Get(r.Context(), r.PathValue("id"))
	w.Header().Set("Content-Type", "application/json")
	if err != nil {
		w.WriteHeader(http.StatusBadGateway)
		_ = json.NewEncoder(w).Encode(model.PaymentView{Error: err.Error()})
		return
	}
	_ = json.NewEncoder(w).Encode(payment)
}

func (c *HTTP) render(w http.ResponseWriter, body string, page view.Page) {
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	if err := view.Render(w, body, page); err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
	}
}

func firstNonEmpty(values ...string) string {
	for _, v := range values {
		if strings.TrimSpace(v) != "" {
			return v
		}
	}
	return ""
}
