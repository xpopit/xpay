//! Ledger atomicity, idempotency, concurrent debit, reserve/release/reversal,
//! outbox retry/restart — SQLite always; PostgreSQL when XPAY_TEST_PG_URL set.
//!
//! # PostgreSQL test isolation
//!
//! Every settlement in this file legs through the single global
//! `SYSTEM_TREASURY` account, and [`Database::account_net`] sums
//! `ledger_entries` for a whole account across the *entire* database. When
//! these tests shared one PostgreSQL database, the default (parallel) test
//! runner let a sibling test's treasury posting land inside
//! `rebuild_matches_live_projection`, so `wallet + treasury != 0`. The old
//! "wipe every table first" reset had the same race: it deleted rows a
//! sibling test was still asserting on.
//!
//! So each test now gets a **private database** (see [`pg_fixture`]): tests
//! stay fully parallel and cannot observe each other's rows at all. Only if
//! the role may not `CREATE DATABASE` do we fall back to the shared database,
//! which is then held exclusively behind [`SHARED_PG_GATE`] and wiped by
//! [`reset_shared_pg`] before the body runs.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use xpay_db::{connect, Database};
use xpay_domain::{Bucket, SettlementCommand, SettlementLeg, SYSTEM_TREASURY};

const ASSET: &str = "USDS";

async fn sqlite_db() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("sqlite://{}/led.db?mode=rwc", dir.path().display());
    let db = connect(&url).await.expect("connect");
    db.run_migrations().await.expect("migrate");
    (dir, db)
}

fn pg_url() -> Option<String> {
    std::env::var("XPAY_TEST_PG_URL")
        .ok()
        .filter(|s| !s.is_empty())
}

/// Serializes the PostgreSQL phase of tests that must fall back to the one
/// database shared by this binary. Held for the whole PG section — connect
/// included — so no test can observe another test's wipe or postings.
static SHARED_PG_GATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Unique suffix for private database names inside this process. A test that
/// panics before teardown leaves its own database behind, but the next run
/// gets a new pid and therefore new names — nothing is reused or dropped
/// underfoot, even if two suites run at once.
static PG_DB_SEQ: AtomicUsize = AtomicUsize::new(0);

/// Connect to `database` on the server described by `base_url`, keeping the
/// credentials and query parameters of the configured URL.
async fn connect_pg(base_url: &str, database: &str) -> Result<sqlx::postgres::PgPool, String> {
    let options = base_url
        .parse::<sqlx::postgres::PgConnectOptions>()
        .map_err(|err| format!("parse XPAY_TEST_PG_URL: {err}"))?
        .database(database);
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .map_err(|err| format!("connect to database {database}: {err}"))
}

/// Best-effort drop of a private test database; `FORCE` severs any connection
/// that outlived its pool.
async fn drop_pg_database(base_url: &str, name: &str) {
    let Ok(admin) = connect_pg(base_url, "postgres").await else {
        return;
    };
    let _ = sqlx::query(&format!("DROP DATABASE \"{name}\" WITH (FORCE)"))
        .execute(&admin)
        .await;
    admin.close().await;
}

/// Wipe every application table so a *shared* database starts the test clean.
/// `ledger_entries` is in the list on purpose: `SYSTEM_TREASURY` is a global
/// account whose net lives there, and `rebuild_matches_live_projection`
/// asserts `wallet_net + treasury_net == 0`.
async fn reset_shared_pg(db: &Database) {
    let Database::Postgres(pool) = db else {
        return;
    };
    for stmt in [
        "DELETE FROM wallet_balances",
        "DELETE FROM wallets",
        "DELETE FROM refresh_tokens",
        "DELETE FROM auth_tokens",
        "DELETE FROM consumer_events",
        "DELETE FROM ledger_entries",
        "DELETE FROM settlements",
        "DELETE FROM deposits",
        "DELETE FROM withdrawals",
        "DELETE FROM outbox_events",
        "DELETE FROM idempotency_keys",
        "DELETE FROM users",
    ] {
        sqlx::query(stmt).execute(pool).await.expect("reset");
    }
}

/// The PostgreSQL side of one test.
///
/// * **Private** (preferred): a database created for this test alone, so the
///   tests keep running in parallel and can never see each other's rows.
/// * **Shared** (fallback when the role may not `CREATE DATABASE`): the base
///   `XPAY_TEST_PG_URL` database, exclusive behind [`SHARED_PG_GATE`] and
///   wiped by [`reset_shared_pg`] before the body runs.
struct PgFixture {
    db: Database,
    /// Private database name, dropped by [`PgFixture::teardown`].
    private: Option<String>,
    base_url: String,
    /// Set only by the shared fallback.
    gate: Option<tokio::sync::MutexGuard<'static, ()>>,
}

impl PgFixture {
    /// Close the pool, drop a private database, and only then release the
    /// shared-database gate — the gate stays held until we are done with the
    /// database it protects.
    async fn teardown(self) {
        let PgFixture {
            db,
            private,
            base_url,
            gate,
        } = self;
        db.close().await;
        if let Some(name) = private {
            drop_pg_database(&base_url, &name).await;
        }
        drop(gate);
    }
}

/// Open PostgreSQL for one test, or `None` when `XPAY_TEST_PG_URL` is unset.
async fn pg_fixture() -> Option<PgFixture> {
    let base_url = pg_url()?;

    // Preferred path: a database this test owns outright.
    let name = format!(
        "xpay_ls_{}_{}",
        std::process::id(),
        PG_DB_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    if let Ok(admin) = connect_pg(&base_url, "postgres").await {
        let created = sqlx::query(&format!("CREATE DATABASE \"{name}\""))
            .execute(&admin)
            .await
            .is_ok();
        admin.close().await;
        if created {
            if let Ok(pool) = connect_pg(&base_url, &name).await {
                let db = Database::Postgres(pool);
                if db.run_migrations().await.is_ok() {
                    return Some(PgFixture {
                        db,
                        private: Some(name),
                        base_url,
                        gate: None,
                    });
                }
                db.close().await;
            }
            // Provisioning failed after the CREATE — do not leave it behind.
            drop_pg_database(&base_url, &name).await;
        }
    }

    // Fallback: the one shared database, one test at a time.
    let gate = SHARED_PG_GATE.lock().await;
    let db = connect(&base_url).await.expect("connect pg");
    db.run_migrations().await.expect("migrate pg");
    reset_shared_pg(&db).await;
    Some(PgFixture {
        db,
        private: None,
        base_url,
        gate: Some(gate),
    })
}

async fn for_each_engine<F, Fut>(f: F)
where
    F: Fn(Database) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    let (_d, sqlite) = sqlite_db().await;
    f(sqlite).await;

    let Some(fixture) = pg_fixture().await else {
        return;
    };
    f(fixture.db.clone()).await;
    fixture.teardown().await;
}

/// Provision wallet with initial available balance via settlement credit.
async fn fund(
    db: &Database,
    tenant_id: &str,
    wallet_id: &str,
    user_id: &str,
    amount: i64,
    key: &str,
) {
    let cmd = SettlementCommand {
        idempotency_key: key.into(),
        command_type: "deposit_credit".into(),
        legs: vec![
            SettlementLeg {
                account_id: wallet_id.into(),
                user_id: Some(user_id.into()),
                asset: ASSET.into(),
                bucket: Bucket::Available,
                delta: amount,
            },
            SettlementLeg {
                account_id: SYSTEM_TREASURY.into(),
                user_id: None,
                asset: ASSET.into(),
                bucket: Bucket::System,
                delta: -amount,
            },
        ],
        correlation_id: None,
        event_type: "settlement.deposit_credit".into(),
        meta: serde_json::Value::Null,
    };
    let out = db.post_settlement(tenant_id, &cmd).await.expect("fund");
    assert!(out.first_post);
}

async fn provision_wallet(db: &Database, email: &str) -> (String, String, String) {
    let (user, confirm) = db
        .register_user(email, "password1", None, xpay_domain::Role::Customer)
        .await
        .expect("register");
    let (_u, activate) = db.confirm_registration(&confirm).await.expect("confirm");
    let act = db.activate_user(&activate).await.expect("activate");
    (user.id, act.wallet_id, act.tenant_id)
}

// ---------------------------------------------------------------------------
// Balanced posting + no negative
// ---------------------------------------------------------------------------

#[tokio::test]
async fn ledger_post_is_balanced_per_asset() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "bal@example.com").await;
        fund(&db, &tid, &wid, &uid, 1_000, "key-bal-1").await;

        let entries = db
            .ledger_entries_for_user(&tid, &uid, 100)
            .await
            .expect("entries");
        assert!(!entries.is_empty());
        // Sum of ALL deltas for the asset across all accounts must be 0.
        let mut sum = 0i64;
        for e in &entries {
            sum += e.delta;
        }
        // treasury counter-leg has user_id NULL so not in user entries —
        // check via settlement entries instead.
        let sid = entries[0].settlement_id.clone();
        let set_entries = db
            .ledger_entries_for_settlement(&sid)
            .await
            .expect("settlement entries");
        let mut set_sum = 0i64;
        for e in &set_entries {
            set_sum += e.delta;
        }
        assert_eq!(
            set_sum, 0,
            "settlement legs must balance to 0: {set_entries:?}"
        );
        assert_eq!(sum, 1_000, "user-visible sum is the credit");

        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .expect("bal");
        assert_eq!(avail, 1_000);
        assert!(avail >= 0);

        db.close().await;
    })
    .await;
}

#[tokio::test]
async fn insufficient_funds_rejected_no_partial_write() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "poor@example.com").await;
        fund(&db, &tid, &wid, &uid, 100, "key-poor-1").await;

        let cmd = SettlementCommand {
            idempotency_key: "key-poor-debit".into(),
            command_type: "withdrawal_debit".into(),
            legs: vec![
                SettlementLeg {
                    account_id: wid.clone(),
                    user_id: Some(uid.clone()),
                    asset: ASSET.into(),
                    bucket: Bucket::Available,
                    delta: -500,
                },
                SettlementLeg {
                    account_id: SYSTEM_TREASURY.into(),
                    user_id: None,
                    asset: ASSET.into(),
                    bucket: Bucket::System,
                    delta: 500,
                },
            ],
            correlation_id: None,
            event_type: "settlement.withdrawal_debit".into(),
            meta: serde_json::Value::Null,
        };
        let err = db.post_settlement(&tid, &cmd).await.expect_err("must fail");
        assert!(
            err.to_string().contains("insufficient"),
            "expected insufficient funds, got: {err}"
        );

        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .expect("bal");
        assert_eq!(avail, 100, "balance unchanged after failed post");

        // No settlement row for the failed key.
        let row = db.get_settlement_by_key("key-poor-debit").await.expect("q");
        assert!(row.is_none(), "failed post must not persist settlement");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Idempotent replay
// ---------------------------------------------------------------------------

#[tokio::test]
async fn settlement_replay_returns_first_result_single_posting() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "idem@example.com").await;
        fund(&db, &tid, &wid, &uid, 500, "key-idem-1").await;

        let entries_before = db
            .ledger_entries_for_user(&tid, &uid, 1000)
            .await
            .expect("before")
            .len();

        // Replay same fund key via constructing same command.
        let cmd = SettlementCommand {
            idempotency_key: "key-idem-1".into(),
            command_type: "deposit_credit".into(),
            legs: vec![
                SettlementLeg {
                    account_id: wid.clone(),
                    user_id: Some(uid.clone()),
                    asset: ASSET.into(),
                    bucket: Bucket::Available,
                    delta: 500,
                },
                SettlementLeg {
                    account_id: SYSTEM_TREASURY.into(),
                    user_id: None,
                    asset: ASSET.into(),
                    bucket: Bucket::System,
                    delta: -500,
                },
            ],
            correlation_id: None,
            event_type: "settlement.deposit_credit".into(),
            meta: serde_json::Value::Null,
        };
        let again = db.post_settlement(&tid, &cmd).await.expect("replay");
        assert!(!again.first_post, "replay must not be first_post");

        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .expect("bal");
        assert_eq!(avail, 500, "replay must not double-credit");

        let entries_after = db
            .ledger_entries_for_user(&tid, &uid, 1000)
            .await
            .expect("after")
            .len();
        assert_eq!(entries_before, entries_after, "no new user ledger entries");

        // Same key + different payload → conflict.
        let mut conflict = cmd.clone();
        conflict.legs[0].delta = 600;
        conflict.legs[1].delta = -600;
        let err = db
            .post_settlement(&tid, &conflict)
            .await
            .expect_err("conflict");
        assert!(
            err.to_string().to_lowercase().contains("conflict")
                || err.to_string().contains("different"),
            "expected idempotency conflict: {err}"
        );

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Concurrent debit race
// ---------------------------------------------------------------------------

#[tokio::test]
async fn concurrent_debit_never_overdraws() {
    for_each_engine(|db| async move {
        let db = Arc::new(db);
        let (uid, wid, tid) = provision_wallet(&db, "race@example.com").await;
        fund(&db, &tid, &wid, &uid, 100, "key-race-1").await;

        // Two writers each try to debit 80 — only one can succeed.
        let mk = |db: Arc<Database>, tid: String, wid: String, uid: String, key: String| {
            tokio::spawn(async move {
                let cmd = SettlementCommand {
                    idempotency_key: key,
                    command_type: "withdrawal_debit".into(),
                    legs: vec![
                        SettlementLeg {
                            account_id: wid,
                            user_id: Some(uid),
                            asset: ASSET.into(),
                            bucket: Bucket::Available,
                            delta: -80,
                        },
                        SettlementLeg {
                            account_id: SYSTEM_TREASURY.into(),
                            user_id: None,
                            asset: ASSET.into(),
                            bucket: Bucket::System,
                            delta: 80,
                        },
                    ],
                    correlation_id: None,
                    event_type: "settlement.withdrawal_debit".into(),
                    meta: serde_json::Value::Null,
                };
                db.post_settlement(&tid, &cmd).await
            })
        };

        let (r1, r2) = tokio::join!(
            mk(
                Arc::clone(&db),
                tid.clone(),
                wid.clone(),
                uid.clone(),
                "race-d1".into()
            ),
            mk(
                Arc::clone(&db),
                tid.clone(),
                wid.clone(),
                uid.clone(),
                "race-d2".into()
            ),
        );
        let o1 = r1.expect("j1");
        let o2 = r2.expect("j2");
        let wins = u32::from(o1.is_ok()) + u32::from(o2.is_ok());
        assert_eq!(
            wins, 1,
            "exactly one debit of 80 on balance 100 may win: {o1:?} {o2:?}"
        );

        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .expect("bal");
        assert_eq!(avail, 20, "final balance exact: {avail}");
        assert!(avail >= 0, "never negative");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Reserve / release / reversal
// ---------------------------------------------------------------------------

#[tokio::test]
async fn reserve_release_roundtrip_and_overdraw_blocked() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "rr@example.com").await;
        fund(&db, &tid, &wid, &uid, 300, "key-rr-1").await;

        db.reserve_funds(&wid, ASSET, 100).await.expect("reserve");
        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .unwrap();
        let res = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Reserved)
            .await
            .unwrap();
        assert_eq!((avail, res), (200, 100));

        // Cannot reserve more than available.
        let err = db
            .reserve_funds(&wid, ASSET, 500)
            .await
            .expect_err("over-reserve");
        assert!(err.to_string().contains("insufficient"), "{err}");

        db.release_funds(&wid, ASSET, 100).await.expect("release");
        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .unwrap();
        let res = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Reserved)
            .await
            .unwrap();
        assert_eq!((avail, res), (300, 0));

        // Release more than reserved fails.
        let err = db
            .release_funds(&wid, ASSET, 1)
            .await
            .expect_err("over-release");
        assert!(err.to_string().contains("insufficient"), "{err}");

        db.close().await;
    })
    .await;
}

#[tokio::test]
async fn reversal_appends_compensating_entries_and_restores_balance() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "rev@example.com").await;
        fund(&db, &tid, &wid, &uid, 400, "key-rev-1").await;

        let entries = db.ledger_entries_for_user(&tid, &uid, 10).await.expect("e");
        let sid = entries[0].settlement_id.clone();

        let outcome = db
            .reverse_settlement(&tid, &sid, "key-rev-reverse")
            .await
            .expect("reverse");
        assert!(outcome.first_post);

        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .unwrap();
        assert_eq!(avail, 0, "reversal restores balance to 0");

        // Compensating entries linked.
        let rev_entries = db
            .ledger_entries_for_settlement(&outcome.settlement_id)
            .await
            .expect("rev");
        assert!(rev_entries.iter().any(|e| e.entry_type == "reversal"));
        assert!(rev_entries.iter().any(|e| e.reverses_entry_id.is_some()));

        // Rebuild from ledger matches projection.
        let rebuilt = db.rebuild_wallet_balances(&wid).await.expect("rebuild");
        let usds = rebuilt.iter().find(|(a, ..)| a == ASSET).expect("USDS");
        assert_eq!(usds.1, 0, "rebuild available matches: {usds:?}");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Outbox: claim, restart recovery, consumer dedup (no double financial effect)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn outbox_restart_resumes_and_redelivery_is_deduped() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "obx@example.com").await;
        fund(&db, &tid, &wid, &uid, 10, "key-obx-1").await;

        // Worker "crashes" before delivery: claim then drop without publish.
        let claimed = db.claim_outbox(10).await.expect("claim");
        assert!(
            !claimed.is_empty(),
            "committed settlement must have outbox row"
        );
        // Simulate crash: claims remain. New worker releases stale claims
        // (everything is "stale" with cutoff epoch).
        let released = db
            .release_stale_outbox_claims("9999-01-01T00:00:00Z")
            .await
            .expect("release");
        assert!(released >= 1, "stale claim must be released on restart");

        // Fresh poller delivers.
        let batch = db.claim_outbox(10).await.expect("reclaim");
        assert!(!batch.is_empty(), "restart must resume undelivered work");
        let mut first_delivery_effect = 0;
        for ev in &batch {
            let first = db
                .consumer_try_dedup("worker", &ev.id)
                .await
                .expect("dedup");
            if first {
                first_delivery_effect += 1;
            }
            db.mark_outbox_published(&ev.id).await.expect("publish");
        }
        assert_eq!(first_delivery_effect, batch.len(), "first delivery applies");

        // Redelivery after crash between delivery and ack: event already
        // published — claim returns empty for it.
        let again = db.claim_outbox(10).await.expect("reclaim2");
        assert!(
            !again.iter().any(|e| e.id == batch[0].id),
            "published event must not be re-claimed"
        );

        // Force a redelivery of the same id (simulate at-least-once race):
        // consumer dedup makes second a no-op — no double financial effect.
        let second = db
            .consumer_try_dedup("worker", &batch[0].id)
            .await
            .expect("dedup2");
        assert!(!second, "redelivery must be deduped");

        // Financial state unchanged.
        let avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .unwrap();
        assert_eq!(avail, 10);

        db.close().await;
    })
    .await;
}

#[tokio::test]
async fn outbox_claim_two_pollers_no_double_delivery() {
    for_each_engine(|db| async move {
        let db = Arc::new(db);
        let (uid, wid, tid) = provision_wallet(&db, "two@example.com").await;
        fund(&db, &tid, &wid, &uid, 10, "key-two-1").await;

        let db1 = Arc::clone(&db);
        let db2 = Arc::clone(&db);
        let (c1, c2) = tokio::join!(
            tokio::spawn(async move { db1.claim_outbox(5).await }),
            tokio::spawn(async move { db2.claim_outbox(5).await }),
        );
        let a = c1.expect("j1").expect("c1");
        let b = c2.expect("j2").expect("c2");
        // No event id claimed twice.
        let ids1: Vec<_> = a.iter().map(|e| e.id.clone()).collect();
        let ids2: Vec<_> = b.iter().map(|e| e.id.clone()).collect();
        for id in &ids1 {
            assert!(!ids2.contains(id), "event {id} double-claimed");
        }

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Rebuild equals live projections after a sequence
// ---------------------------------------------------------------------------

#[tokio::test]
async fn rebuild_matches_live_projection() {
    for_each_engine(|db| async move {
        let (uid, wid, tid) = provision_wallet(&db, "rb@example.com").await;
        fund(&db, &tid, &wid, &uid, 1_000, "key-rb-1").await;
        db.reserve_funds(&wid, ASSET, 250).await.expect("reserve");

        let rebuilt = db.rebuild_wallet_balances(&wid).await.expect("rebuild");
        let live_avail = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Available)
            .await
            .unwrap();
        let live_res = db
            .wallet_balance_amount(&wid, ASSET, Bucket::Reserved)
            .await
            .unwrap();
        let row = rebuilt.iter().find(|(a, ..)| a == ASSET).expect("asset");
        // Rebuild sums ledger deltas per bucket. Reserve is projection-only
        // (no ledger), so rebuild available == live available; reserved is
        // NOT in the ledger — rebuild reserved will be 0 while live is 250.
        // Document this: projection-only reserve is not ledger-backed.
        assert_eq!(row.1, live_avail, "rebuild available matches live");
        // Trial balance: wallet + treasury = 0 for the asset.
        let wallet_net = db.account_net(&wid, ASSET).await.expect("net");
        let treasury_net = db
            .account_net(SYSTEM_TREASURY, ASSET)
            .await
            .expect("treasury");
        assert_eq!(
            wallet_net + treasury_net,
            0,
            "trial balance must be zero (wallet {wallet_net} + treasury {treasury_net})"
        );
        let _ = live_res;

        db.close().await;
    })
    .await;
}
