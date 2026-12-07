package service

import (
	"context"
	"fmt"
	"strings"
	"time"

	"github.com/velixio/paymux/examples/payment-tester/internal/model"
	paymux "github.com/velixio/paymux/sdk/go"
)

// Payments talks to the xPay / Paymux merchant API.
type Payments struct {
	client *paymux.Client
	public string
}

// NewPayments builds a service around the Go SDK client.
func NewPayments(client *paymux.Client, publicBase string) *Payments {
	return &Payments{client: client, public: strings.TrimRight(publicBase, "/")}
}

// Create starts a test payment and points return_url back at this app.
func (s *Payments) Create(ctx context.Context, form model.CreateForm) (model.PaymentView, error) {
	if form.Amount <= 0 {
		return model.PaymentView{}, fmt.Errorf("amount must be > 0 (minor units)")
	}
	currency := strings.ToUpper(strings.TrimSpace(form.Currency))
	if currency == "" {
		currency = "INR"
	}
	orderRef := strings.TrimSpace(form.OrderRef)
	if orderRef == "" {
		orderRef = fmt.Sprintf("tester-%d", time.Now().UnixNano())
	}
	idem := orderRef + "-payment"
	country := strings.ToUpper(strings.TrimSpace(form.Country))
	if country == "" {
		country = "IN"
	}
	params := paymux.CreatePaymentParams{
		Amount:      form.Amount,
		Currency:    currency,
		OrderRef:    orderRef,
		Description: strings.TrimSpace(form.Description),
		ReturnURL:   s.public + "/return",
		Customer: &paymux.Customer{
			Name:  strings.TrimSpace(form.Name),
			Email: strings.TrimSpace(form.Email),
			Billing: &paymux.BillingAddress{
				Country:   country,
				StateCode: strings.TrimSpace(form.StateCode),
			},
		},
	}
	if params.Customer.Name == "" {
		params.Customer.Name = "Test Buyer"
	}
	payment, err := s.client.Payments.Create(ctx, params, paymux.WithIdempotencyKey(idem))
	if err != nil {
		return model.PaymentView{}, err
	}
	return toView(payment), nil
}

// Get fetches one payment by id.
func (s *Payments) Get(ctx context.Context, id string) (model.PaymentView, error) {
	payment, err := s.client.Payments.Get(ctx, id)
	if err != nil {
		return model.PaymentView{}, err
	}
	return toView(payment), nil
}

// List returns the newest payments.
func (s *Payments) List(ctx context.Context, limit int) ([]model.PaymentView, error) {
	if limit <= 0 || limit > 50 {
		limit = 20
	}
	page, err := s.client.Payments.List(ctx, paymux.ListPaymentsParams{Limit: limit})
	if err != nil {
		return nil, err
	}
	out := make([]model.PaymentView, 0, len(page.Data))
	for i := range page.Data {
		out = append(out, toView(&page.Data[i]))
	}
	return out, nil
}

// Refund creates a refund (full when amount is 0).
func (s *Payments) Refund(ctx context.Context, paymentID string, form model.RefundForm) (string, error) {
	params := paymux.CreateRefundParams{
		Amount: form.Amount,
		Reason: strings.TrimSpace(form.Reason),
	}
	if params.Reason == "" {
		params.Reason = "payment-tester"
	}
	idem := fmt.Sprintf("%s-refund-%d", paymentID, time.Now().UnixNano())
	refund, err := s.client.Refunds.Create(ctx, paymentID, params, paymux.WithIdempotencyKey(idem))
	if err != nil {
		return "", err
	}
	return refund.ID, nil
}

func toView(p *paymux.Payment) model.PaymentView {
	if p == nil {
		return model.PaymentView{}
	}
	return model.PaymentView{
		ID:             p.ID,
		Status:         string(p.Status),
		Amount:         p.Amount,
		Currency:       p.Currency,
		AmountReceived: p.AmountReceived,
		AmountRefunded: p.AmountRefunded,
		OrderRef:       p.OrderRef,
		Description:    p.Description,
		CheckoutURL:    p.CheckoutURL,
		ReturnURL:      p.ReturnURL,
		LiveMode:       p.LiveMode,
	}
}
