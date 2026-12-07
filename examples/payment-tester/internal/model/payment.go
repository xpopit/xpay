package model

// CreateForm is the HTML/JSON create-payment input.
type CreateForm struct {
	Amount      int64  `json:"amount"`
	Currency    string `json:"currency"`
	OrderRef    string `json:"order_ref"`
	Description string `json:"description"`
	Name        string `json:"name"`
	Email       string `json:"email"`
	StateCode   string `json:"state_code"`
	Country     string `json:"country"`
}

// PaymentView is what the UI and JSON endpoints return.
type PaymentView struct {
	ID             string `json:"id"`
	Status         string `json:"status"`
	Amount         int64  `json:"amount"`
	Currency       string `json:"currency"`
	AmountReceived int64  `json:"amount_received"`
	AmountRefunded int64  `json:"amount_refunded"`
	OrderRef       string `json:"order_ref,omitempty"`
	Description    string `json:"description,omitempty"`
	CheckoutURL    string `json:"checkout_url,omitempty"`
	ReturnURL      string `json:"return_url,omitempty"`
	LiveMode       bool   `json:"livemode"`
	Error          string `json:"error,omitempty"`
}

// RefundForm is the refund request body.
type RefundForm struct {
	Amount int64  `json:"amount"`
	Reason string `json:"reason"`
}

// ReturnQuery is what the hub appends when the buyer comes back.
type ReturnQuery struct {
	PaymentID string
	Status    string
}
