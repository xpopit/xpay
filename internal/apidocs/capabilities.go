package apidocs

import (
	"sort"

	"github.com/xpopit/xpay/pkg/connector"
)

// CapRow is one connector's row of the capability matrix the reference page
// shows: the connector's name and one cell per capability column.
type CapRow struct {
	Name  string
	Cells []string
}

// capColumn is one capability the matrix can show as a column.
type capColumn struct {
	cap   connector.Capability
	label string
}

// capabilityColumns are the matrix's columns in the order docs/capabilities.md
// documents them. A capability no connector declares yet still gets a column
// once something declares it (see capabilityMatrix), so a new one can never be
// silently left out of the page.
var capabilityColumns = []capColumn{
	{connector.CapRefund, "Refunds"},
	{connector.CapDisputeRead, "Disputes: read"},
	{connector.CapDisputeRespond, "Disputes: respond"},
	{connector.CapList, "List (reconciliation)"},
	{connector.CapSettle, "Settlements"},
	{connector.CapCancel, "Cancel checkout"},
	{connector.CapSubscriptionManager, "Provider-managed subscriptions"},
	{connector.CapMandateManager, "Mandates (merchant-triggered)"},
	{connector.CapOAuth, "Connect (OAuth)"},
	{connector.CapWebhookConfig, "Configure webhook"},
	{connector.CapCapture, "Hold and capture"},
	{connector.CapFees, "Fee lines"},
}

// remoteName forwards every call to an HTTP service, so its capabilities are
// whatever that service reports.
const remoteName = "remote"

// capabilityMatrix is the table /docs shows: one column per capability, one
// row per registered connector, sorted by name. The result depends only on
// the infos, not on their order.
func capabilityMatrix(infos []connector.Info) ([]string, []CapRow) {
	cols := append([]capColumn(nil), capabilityColumns...)
	known := map[connector.Capability]bool{}
	for _, c := range cols {
		known[c.cap] = true
	}
	var extra []string
	for _, in := range infos {
		for _, c := range in.Capabilities {
			if !known[c] {
				known[c] = true
				extra = append(extra, string(c))
			}
		}
	}
	sort.Strings(extra)
	for _, c := range extra {
		cols = append(cols, capColumn{connector.Capability(c), c})
	}

	sorted := append([]connector.Info(nil), infos...)
	sort.Slice(sorted, func(i, j int) bool { return sorted[i].Name < sorted[j].Name })

	labels := make([]string, len(cols))
	for i, c := range cols {
		labels[i] = c.label
	}
	rows := make([]CapRow, 0, len(sorted))
	for _, in := range sorted {
		cells := make([]string, len(cols))
		for i, c := range cols {
			switch {
			case in.Name == remoteName:
				cells[i] = "per service"
			case in.Has(c.cap):
				cells[i] = "yes"
			default:
				cells[i] = "-"
			}
		}
		rows = append(rows, CapRow{Name: in.Name, Cells: cells})
	}
	return labels, rows
}
