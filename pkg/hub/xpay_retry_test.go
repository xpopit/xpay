package hub

import (
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"reflect"
	"sync"
	"testing"
	"time"

	"github.com/xpopit/xpay/internal/audit"
	"github.com/xpopit/xpay/internal/events"
	"github.com/xpopit/xpay/internal/jobs"
	"github.com/xpopit/xpay/internal/outbound"
	"github.com/xpopit/xpay/internal/secrets"
	"github.com/xpopit/xpay/internal/settings"
	"github.com/xpopit/xpay/internal/store"
	"github.com/xpopit/xpay/internal/store/storetest"
)

// retryClock is a controllable clock for the queue and the outbound service.
type retryClock struct {
	mu sync.Mutex
	t  time.Time
}

func (c *retryClock) Now() time.Time { c.mu.Lock(); defer c.mu.Unlock(); return c.t }
func (c *retryClock) Add(d time.Duration) {
	c.mu.Lock()
	c.t = c.t.Add(d)
	c.mu.Unlock()
}

// The hub must read webhook_retry_schedule from settings and hand it to
// outbound, so a configured schedule drives the delay before the next attempt.
func TestWebhookRetryScheduleWiredFromSetting(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		ctx := context.Background()
		set := settings.New(db)
		if err := db.Write(ctx, func(tx store.Tx) error { return store.SeedOrg(ctx, tx, "xPay", time.Now()) }); err != nil {
			t.Fatal(err)
		}
		if err := set.SeedOrg(ctx, store.DefaultOrgID); err != nil {
			t.Fatal(err)
		}

		// 1. Never changed: the built-in default reaches outbound unchanged.
		if got, want := retrySchedule(set)(), outbound.DefaultRetrySchedule; !reflect.DeepEqual(got, want) {
			t.Fatalf("default schedule = %v, want %v", got, want)
		} else {
			t.Logf("webhook_retry_schedule unset → outbound schedule = %v (built-in default)", got)
		}

		// 2. Configured to 0, 1, 2 seconds: the reader Start wires returns
		//    exactly that (the setting is stored in seconds).
		if err := set.SetOrg(ctx, audit.System, store.DefaultOrgID, "webhook_retry_schedule", json.RawMessage(`[0,1,2]`)); err != nil {
			t.Fatal(err)
		}
		want := []time.Duration{0, time.Second, 2 * time.Second}
		if got := retrySchedule(set)(); !reflect.DeepEqual(got, want) {
			t.Fatalf("configured schedule = %v, want %v", got, want)
		} else {
			t.Logf("webhook_retry_schedule=[0,1,2] seconds → outbound schedule = %v", got)
		}

		// 3. Behavior: with that reader wired into outbound.Options, every
		//    failed attempt books the next one at the configured offset.
		clk := &retryClock{t: time.UnixMilli(1_800_000_000_000).UTC()}
		q := jobs.New(db, jobs.Options{Clock: clk.Now, Logger: slog.New(slog.DiscardHandler)})
		box, err := secrets.NewBox(make([]byte, 32))
		if err != nil {
			t.Fatal(err)
		}
		var mu sync.Mutex
		hits := 0
		sink := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			mu.Lock()
			hits++
			mu.Unlock()
			_, _ = io.Copy(io.Discard, r.Body)
			w.WriteHeader(http.StatusServiceUnavailable)
		}))
		t.Cleanup(sink.Close)
		svc := outbound.New(outbound.Options{DB: db, Queue: q, Box: box, AllowPrivate: true, Now: clk.Now,
			Logger: slog.New(slog.DiscardHandler), RetrySchedule: retrySchedule(set)})
		svc.Register()

		if err := db.Write(ctx, func(tx store.Tx) error {
			return store.InsertApp(ctx, tx, store.App{ID: "app_retry", OrgID: store.DefaultOrgID,
				Name: "Retry", Slug: "retry", Mode: "test", CreatedAt: clk.Now()})
		}); err != nil {
			t.Fatal(err)
		}
		if _, _, err := svc.CreateEndpoint(ctx, outbound.CreateEndpointInput{AppID: "app_retry", URL: sink.URL, Mode: "test"}); err != nil {
			t.Fatal(err)
		}
		if err := db.Write(ctx, func(tx store.Tx) error {
			return svc.Emit(ctx, tx, events.Event{OrgID: store.DefaultOrgID, AppID: "app_retry", Mode: "test",
				Type: "payment.succeeded", ObjectType: "payment", ObjectID: "pay_retry", ObjectVersion: 1,
				Data: map[string]any{"id": "pay_retry"}})
		}); err != nil {
			t.Fatal(err)
		}

		// The first attempt is due immediately (schedule[0] = 0).
		if got := pendingRunAt(t, db, ctx); !got.Equal(clk.Now()) {
			t.Fatalf("first attempt run_at = %v, want %v", got, clk.Now())
		}
		runDue(t, q, ctx)
		if n := sinkHits(&mu, &hits); n != 1 {
			t.Fatalf("attempts after first run = %d, want 1", n)
		}
		// schedule[1] = 1s: the next attempt is booked one second later.
		if got, want := pendingRunAt(t, db, ctx), clk.Now().Add(time.Second); !got.Equal(want) {
			t.Fatalf("attempt 2 run_at = %v, want %v", got, want)
		} else {
			t.Logf("attempt 1 failed at %v; attempt 2 booked at %v (+1s, setting [0,1,2])", clk.Now(), got)
		}

		clk.Add(time.Second)
		runDue(t, q, ctx)
		if n := sinkHits(&mu, &hits); n != 2 {
			t.Fatalf("attempts after second run = %d, want 2", n)
		}
		// schedule[2] = 2s: the third attempt is booked two seconds later.
		if got, want := pendingRunAt(t, db, ctx), clk.Now().Add(2*time.Second); !got.Equal(want) {
			t.Fatalf("attempt 3 run_at = %v, want %v", got, want)
		} else {
			t.Logf("attempt 2 failed at %v; attempt 3 booked at %v (+2s, setting [0,1,2])", clk.Now(), got)
		}

		clk.Add(2 * time.Second)
		runDue(t, q, ctx)
		if n := sinkHits(&mu, &hits); n != 3 {
			t.Fatalf("attempts after third run = %d, want 3", n)
		}
		// The schedule has three steps: after attempt 3 the delivery is
		// terminal, with no further attempt booked.
		if got := pendingRunAt(t, db, ctx); !got.IsZero() {
			t.Fatalf("attempt 4 run_at = %v, want none (schedule exhausted)", got)
		}
		var status string
		var attempts int
		if err := db.Read(ctx, func(q store.Querier) error {
			return q.QueryRowContext(ctx, `SELECT status, attempt_count FROM webhook_deliveries`).Scan(&status, &attempts)
		}); err != nil {
			t.Fatal(err)
		}
		if status != "failed" || attempts != 3 {
			t.Fatalf("delivery status=%s attempts=%d, want failed/3", status, attempts)
		}
		t.Logf("after schedule [0,1,2]: delivery status=%s attempts=%d (no attempt 4 booked)", status, attempts)
	})
}

// pendingRunAt returns the run time of the next pending webhook delivery job,
// or the zero time when no attempt is booked.
func pendingRunAt(t *testing.T, db *store.DB, ctx context.Context) time.Time {
	t.Helper()
	var ms int64
	err := db.Read(ctx, func(q store.Querier) error {
		return q.QueryRowContext(ctx,
			`SELECT run_at FROM jobs WHERE kind = 'webhook.deliver' AND state = 'pending' ORDER BY run_at LIMIT 1`).
			Scan(&ms)
	})
	if errors.Is(err, sql.ErrNoRows) {
		return time.Time{}
	}
	if err != nil {
		t.Fatal(err)
	}
	return time.UnixMilli(ms).UTC()
}

// runDue executes jobs until none are due at the current clock reading.
func runDue(t *testing.T, q *jobs.Queue, ctx context.Context) {
	t.Helper()
	for {
		n, err := q.RunOnce(ctx)
		if err != nil {
			t.Fatal(err)
		}
		if n == 0 {
			return
		}
	}
}

func sinkHits(mu *sync.Mutex, hits *int) int {
	mu.Lock()
	defer mu.Unlock()
	return *hits
}
