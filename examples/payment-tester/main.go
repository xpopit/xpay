// Command payment-tester is a small merchant UI for exercising xPay test payments.
//
//	cp .env.example .env   # set PAYMUX_API_KEY
//	go run .
package main

import (
	"fmt"
	"log"
	"net/http"
	"time"

	"github.com/velixio/paymux/examples/payment-tester/internal/config"
	"github.com/velixio/paymux/examples/payment-tester/internal/controller"
	"github.com/velixio/paymux/examples/payment-tester/internal/service"
	paymux "github.com/velixio/paymux/sdk/go"
)

func main() {
	cfg, err := config.Load()
	if err != nil {
		log.Fatal(err)
	}
	client, err := paymux.New(cfg.APIKey,
		paymux.WithBaseURL(cfg.BaseURL),
		paymux.WithHTTPClient(&http.Client{Timeout: 30 * time.Second}),
		paymux.WithUserAgent("payment-tester"),
	)
	if err != nil {
		log.Fatal(err)
	}
	ctrl := &controller.HTTP{Payments: service.NewPayments(client, cfg.Public)}
	srv := &http.Server{
		Addr:              cfg.Listen,
		Handler:           ctrl.Handler(),
		ReadHeaderTimeout: 5 * time.Second,
	}
	fmt.Printf("payment-tester listening on http://127.0.0.1%s\n", cfg.Listen)
	fmt.Printf("hub=%s return=%s/return\n", cfg.BaseURL, cfg.Public)
	log.Fatal(srv.ListenAndServe())
}
