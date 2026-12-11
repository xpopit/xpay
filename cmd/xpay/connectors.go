package main

// Built-in connectors register themselves in init(). This file is separate
// from main.go so the thin-main line budget never limits the connector list.
import (
	_ "github.com/xpopit/xpay/connectors/cashfree"
	_ "github.com/xpopit/xpay/connectors/paddle"
	_ "github.com/xpopit/xpay/connectors/payu"
	_ "github.com/xpopit/xpay/connectors/razorpay"
	_ "github.com/xpopit/xpay/connectors/remote"
	_ "github.com/xpopit/xpay/connectors/simulator"
	_ "github.com/xpopit/xpay/connectors/stripe"
	_ "github.com/xpopit/xpay/connectors/whop"
	_ "github.com/xpopit/xpay/connectors/zoho"
)
