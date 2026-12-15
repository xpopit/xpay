package apidocs

import (
	"reflect"
	"testing"

	"github.com/xpopit/xpay/pkg/connector"
)

func TestCapabilityMatrixHasAColumnPerCapabilityAndARowPerConnector(t *testing.T) {
	infos := []connector.Info{
		{Name: "stripe", Capabilities: []connector.Capability{connector.CapRefund, connector.CapList}},
		{Name: "cashfree", Capabilities: []connector.Capability{connector.CapRefund}},
		{Name: "remote", Capabilities: []connector.Capability{connector.CapRefund}},
	}
	cols, rows := capabilityMatrix(infos)

	if len(cols) != len(capabilityColumns) {
		t.Fatalf("columns = %d, want the %d documented ones", len(cols), len(capabilityColumns))
	}
	if cols[0] != "Refunds" || cols[len(cols)-1] != "Fee lines" {
		t.Errorf("column order changed: first %q last %q", cols[0], cols[len(cols)-1])
	}
	names := make([]string, len(rows))
	for i, r := range rows {
		names[i] = r.Name
		if len(r.Cells) != len(cols) {
			t.Errorf("%s has %d cells, want %d", r.Name, len(r.Cells), len(cols))
		}
	}
	// Sorted by name, so the page does not depend on registration order.
	if want := []string{"cashfree", "remote", "stripe"}; !reflect.DeepEqual(names, want) {
		t.Errorf("rows = %v, want %v", names, want)
	}

	cellFor := func(row CapRow, label string) string {
		for i, c := range cols {
			if c == label {
				return row.Cells[i]
			}
		}
		t.Fatalf("%s: no column %q", row.Name, label)
		return ""
	}
	if got := cellFor(rows[0], "Refunds"); got != "yes" {
		t.Errorf("cashfree refunds = %q, want yes", got)
	}
	if got := cellFor(rows[0], "List (reconciliation)"); got != "-" {
		t.Errorf("cashfree list = %q, want -", got)
	}
	// The remote connector reports whatever the connected service reports.
	if got := cellFor(rows[1], "Refunds"); got != "per service" {
		t.Errorf("remote refunds = %q, want per service", got)
	}
}

func TestCapabilityMatrixKeepsCapabilitiesTheDocumentedColumnsDoNotKnow(t *testing.T) {
	cols, rows := capabilityMatrix([]connector.Info{
		{Name: "newone", Capabilities: []connector.Capability{connector.CapRefund, "teleport"}},
	})
	if cols[len(cols)-1] != "teleport" {
		t.Fatalf("last column = %q, want the undeclared capability appended", cols[len(cols)-1])
	}
	if got := rows[0].Cells[len(cols)-1]; got != "yes" {
		t.Errorf("newone teleport cell = %q, want yes", got)
	}
}

func TestCapabilityMatrixIsEmptyWithoutRegisteredConnectors(t *testing.T) {
	cols, rows := capabilityMatrix(nil)
	if len(cols) != len(capabilityColumns) {
		t.Errorf("columns = %d, want %d even with no connectors", len(cols), len(capabilityColumns))
	}
	if len(rows) != 0 {
		t.Errorf("rows = %d, want 0", len(rows))
	}
}
