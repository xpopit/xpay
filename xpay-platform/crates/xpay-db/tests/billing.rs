//! Phase 14 plan 02 (SAAS-03): plan catalog, usage metering, quota
//! enforcement and plan-change audit on both engines.
//!
//! SQLite always; PostgreSQL when `XPAY_TEST_PG_URL` is set (private
//! database per test, same fixture pattern as `ledger_settlement.rs`).

use std::sync::atomic::{AtomicUsize, Ordering};

use xpay_db::{connect, current_period_ym, plan_def, Database, PLANS};
use xpay_domain::DomainError;

async fn sqlite_db() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("sqlite://{}/bill.db?mode=rwc", dir.path().display());
    let db = connect(&url).await.expect("connect");
    db.run_migrations().await.expect("migrate");
    (dir, db)
}

fn pg_url() -> Option<String> {
    std::env::var("XPAY_TEST_PG_URL")
        .ok()
        .filter(|s| !s.is_empty())
}

static PG_DB_SEQ: AtomicUsize = AtomicUsize::new(0);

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

async fn drop_pg_database(base_url: &str, name: &str) {
    let Ok(admin) = connect_pg(base_url, "postgres").await else {
        return;
    };
    let _ = sqlx::query(&format!("DROP DATABASE \"{name}\" WITH (FORCE)"))
        .execute(&admin)
        .await;
    admin.close().await;
}

struct PgFixture {
    db: Database,
    name: String,
    base_url: String,
}

impl PgFixture {
    async fn teardown(self) {
        drop_pg_database(&self.base_url, &self.name).await;
    }
}

async fn pg_fixture() -> Option<PgFixture> {
    let base_url = pg_url()?;
    let name = format!(
        "xpay_billing_{}_{}",
        std::process::id(),
        PG_DB_SEQ.fetch_add(1, Ordering::SeqCst)
    );
    {
        let admin = connect_pg(&base_url, "postgres").await.expect("admin");
        let _ = sqlx::query(&format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"))
            .execute(&admin)
            .await;
        sqlx::query(&format!("CREATE DATABASE \"{name}\""))
            .execute(&admin)
            .await
            .expect("create test db");
        admin.close().await;
    }
    let pool = connect_pg(&base_url, &name).await.expect("connect test db");
    let db = Database::Postgres(pool);
    db.run_migrations().await.expect("migrate test db");
    Some(PgFixture { db, name, base_url })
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

async fn provision(db: &Database, email: &str) -> (String, String, String) {
    let (user, confirm) = db
        .register_user(email, "password1", None, xpay_domain::Role::Customer)
        .await
        .expect("register");
    let (_u, activate) = db.confirm_registration(&confirm).await.expect("confirm");
    let act = db.activate_user(&activate).await.expect("activate");
    (user.id, act.wallet_id, act.tenant_id)
}

// ---------------------------------------------------------------------------
// Catalog
// ---------------------------------------------------------------------------

#[test]
fn catalog_is_complete_and_looked_up() {
    assert_eq!(PLANS.len(), 3);
    let free = plan_def("free").expect("free");
    assert_eq!(free.price_satang, 0);
    let pro = plan_def("pro").expect("pro");
    assert_eq!(pro.price_satang, 99_900);
    let biz = plan_def("business").expect("business");
    assert_eq!(biz.price_satang, 299_900);
    assert!(plan_def("nope").is_none());
    // Count quotas exist on every plan; free is the smallest.
    for p in PLANS {
        assert!(p.quotas.iter().any(|(m, _)| *m == "deposits_count"));
        assert!(p.quotas.iter().any(|(m, _)| *m == "withdrawals_count"));
    }
    assert!(
        free.quotas[0].1 < pro.quotas[0].1 && pro.quotas[0].1 < biz.quotas[0].1,
        "quotas must grow with the tier"
    );
}

// ---------------------------------------------------------------------------
// Plan change + audit
// ---------------------------------------------------------------------------

#[tokio::test]
async fn plan_change_persists_and_audits() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "plan@example.com").await;
        assert_eq!(db.get_tenant_plan(&tenant).await.expect("plan"), "free");

        db.set_tenant_plan(&tenant, "pro", &uid)
            .await
            .expect("set pro");
        assert_eq!(db.get_tenant_plan(&tenant).await.expect("plan"), "pro");

        // Same-plan write is a no-op: no second audit row.
        db.set_tenant_plan(&tenant, "pro", &uid)
            .await
            .expect("set pro again");
        // Unknown plan rejected before any write.
        assert!(
            db.set_tenant_plan(&tenant, "enterprise", &uid)
                .await
                .is_err(),
            "unknown plan must fail"
        );

        let changes = db.list_plan_changes(&tenant, 10).await.expect("audit");
        assert_eq!(changes.len(), 1, "one audit row: {changes:?}");
        assert_eq!(changes[0].1.as_deref(), Some("free"), "from_plan");
        assert_eq!(changes[0].2, "pro", "to_plan");
        assert_eq!(changes[0].3, uid, "changed_by");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Usage metering on the money paths
// ---------------------------------------------------------------------------

#[tokio::test]
async fn deposits_and_withdrawals_meter_usage() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "meter@example.com").await;
        let period = current_period_ym();

        let d = db
            .create_deposit(&tenant, &uid, "METER-1", 250, "USDS")
            .await
            .expect("deposit");
        assert_eq!(d.tenant_id, tenant);

        let w = db
            .create_withdrawal(&tenant, &uid, 40, "USDS")
            .await
            .expect("withdrawal");

        assert_eq!(
            db.get_usage(&tenant, &period, "deposits_count")
                .await
                .expect("count"),
            1
        );
        assert_eq!(
            db.get_usage(&tenant, &period, "deposits_volume")
                .await
                .expect("volume"),
            250
        );
        assert_eq!(
            db.get_usage(&tenant, &period, "withdrawals_count")
                .await
                .expect("count"),
            1
        );
        assert_eq!(
            db.get_usage(&tenant, &period, "withdrawals_volume")
                .await
                .expect("volume"),
            40
        );

        // Metering is tenant-scoped: another tenant sees zeros.
        let (uid2, _w2, tenant2) = provision(&db, "meter-b@example.com").await;
        let _ = uid2;
        assert_eq!(
            db.get_usage(&tenant2, &period, "deposits_count")
                .await
                .expect("count"),
            0
        );

        // Unknown period → 0 (no phantom rows).
        assert_eq!(
            db.get_usage(&tenant, "1999-01", "deposits_count")
                .await
                .expect("count"),
            0
        );

        let _ = w;
        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Quota enforcement (402 path): the count bump and the check share one
// transaction, so the row at the limit rejects the next creation and
// writes nothing.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn quota_rejects_over_limit_and_writes_nothing() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "quota@example.com").await;
        let period = current_period_ym();
        let free_limit = plan_def("free")
            .expect("free")
            .quotas
            .iter()
            .find(|(m, _)| *m == "deposits_count")
            .expect("quota")
            .1;

        // Seed the counter at the limit (cheaper than creating 100 rows).
        match &db {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO billing_usage (tenant_id, period_ym, metric, value) VALUES (?, ?, 'deposits_count', ?)",
                )
                .bind(&tenant)
                .bind(&period)
                .bind(free_limit)
                .execute(pool)
                .await
                .expect("seed");
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO billing_usage (tenant_id, period_ym, metric, value) VALUES ($1, $2, 'deposits_count', $3)",
                )
                .bind(&tenant)
                .bind(&period)
                .bind(free_limit)
                .execute(pool)
                .await
                .expect("seed");
            }
        }

        let err = db
            .create_deposit(&tenant, &uid, "OVER-1", 10, "USDS")
            .await
            .expect_err("over-quota must fail");
        assert!(
            matches!(
                err,
                xpay_db::DbError::Domain(DomainError::QuotaExceeded { .. })
            ),
            "expected QuotaExceeded, got: {err}"
        );

        // Nothing persisted: counter unchanged, no deposit row.
        assert_eq!(
            db.get_usage(&tenant, &period, "deposits_count")
                .await
                .expect("count"),
            free_limit,
            "failed creation must not bump the counter"
        );
        assert!(
            db.get_deposit("OVER-1", &tenant).await.expect("read").is_none(),
            "no deposit row for the rejected creation"
        );

        // A withdrawal still works (its own quota is untouched).
        db.create_withdrawal(&tenant, &uid, 5, "USDS")
            .await
            .expect("withdrawal allowed");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// quota_limit reads the tenant's plan
// ---------------------------------------------------------------------------

#[tokio::test]
async fn quota_limit_follows_plan() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "limits@example.com").await;
        let free = db
            .quota_limit(&tenant, "deposits_count")
            .await
            .expect("free limit")
            .expect("free has a limit");
        db.set_tenant_plan(&tenant, "business", &uid)
            .await
            .expect("upgrade");
        let biz = db
            .quota_limit(&tenant, "deposits_count")
            .await
            .expect("business limit")
            .expect("business has a limit");
        assert!(biz > free, "higher tier, higher limit ({free} -> {biz})");
        // Volume metrics are unbounded (no overage pricing yet).
        assert!(
            db.quota_limit(&tenant, "deposits_volume")
                .await
                .expect("volume limit")
                .is_none(),
            "volume must be unbounded"
        );
        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Plan 06: demo invoice lifecycle (D06 partial approval) — both engines.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn invoice_lifecycle_create_issue_pay_void() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "inv@example.com").await;

        // Create: draft with a snapshot; number shape INV-YYYYMM-xxxxxxxx.
        let inv = db
            .create_invoice(&tenant, "2026-12", "free", 0, "[]", &uid)
            .await
            .expect("create");
        assert_eq!(inv.status, "draft");
        assert_eq!(inv.period_ym, "2026-12");
        assert_eq!(inv.total_satang, 0);
        assert!(
            inv.invoice_number.starts_with("INV-202612-"),
            "{}",
            inv.invoice_number
        );
        assert_eq!(inv.invoice_number.len(), "INV-202612-".len() + 8);

        // Duplicate live period → conflict (partial unique index).
        let err = db
            .create_invoice(&tenant, "2026-12", "free", 0, "[]", &uid)
            .await
            .expect_err("duplicate period");
        assert!(
            matches!(err, xpay_db::DbError::Sqlx(_)),
            "unique violation expected: {err}"
        );

        // Malformed period rejected before any write.
        assert!(
            db.create_invoice(&tenant, "12/2026", "free", 0, "[]", &uid)
                .await
                .is_err(),
            "bad period must fail"
        );

        // Status machine: issue → pay; guards everywhere.
        assert!(db.issue_invoice(&inv.id, &tenant).await.expect("issue"));
        assert!(
            !db.issue_invoice(&inv.id, &tenant).await.expect("re-issue"),
            "cannot re-issue"
        );
        assert!(
            !db.pay_invoice(&inv.id, &tenant, &uid).await.is_err(),
            "pay after issue must succeed"
        );
        assert!(
            !db.pay_invoice(&inv.id, &tenant, &uid)
                .await
                .expect("re-pay"),
            "cannot pay twice"
        );
        assert!(
            !db.void_invoice(&inv.id, &tenant, "late")
                .await
                .expect("void call"),
            "a paid invoice must refuse voiding"
        );

        // Foreign tenant sees nothing.
        let (uid2, _w2, tenant2) = provision(&db, "inv-b@example.com").await;
        let _ = uid2;
        assert!(
            db.get_invoice(&inv.id, &tenant2)
                .await
                .expect("scoped read")
                .is_none(),
            "cross-tenant read must be None"
        );

        db.close().await;
    })
    .await;
}
