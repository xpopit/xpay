// Command framework is an example custom xPay binary: the standard commands
// and built-in connectors, an extra connector linked in by import, and a Go
// hook. Build and run it like the xpay binary:
//
//	go build -o xpay-custom ./examples/framework
//	./xpay-custom serve
//
// See docs/extending.md.
package main

import (
	"context"
	"log/slog"

	"github.com/xpopit/xpay/pkg/framework"
	"github.com/xpopit/xpay/pkg/hub"

	// An extra connector: importing it registers it.
	_ "github.com/xpopit/xpay/examples/framework/demopay"
)

func main() {
	framework.Main(func(app *hub.App) {
		// Runs after the payment has committed. It cannot change the payment;
		// an error is logged and raised as an ops alert.
		app.OnPaymentSucceeded(func(_ context.Context, e hub.PaymentEvent) error {
			slog.Info("payment succeeded", "payment", e.Payment.ID, "order_ref", e.Payment.OrderRef,
				"amount", e.Payment.Amount, "currency", e.Payment.Currency)
			return nil
		})

		// Prefer one connector for large payments. This only reorders the
		// accounts routing already allows.
		app.OnRoute(func(r hub.RouteRequest) []string {
			if r.Currency == "INR" && r.Amount >= 5_000_000 { // Rs 50,000 and up
				return []string{"razorpay"}
			}
			return nil
		})
	})
}
