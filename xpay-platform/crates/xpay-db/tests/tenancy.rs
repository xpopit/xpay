//! Phase 14 tenancy (D10): personal tenant at activation, membership
//! resolution, and shared-schema isolation on both engines.
//!
//! SQLite always; PostgreSQL when `XPAY_TEST_PG_URL` is set (private
//! database per test, same fixture pattern as `ledger_settlement.rs`).

use std::sync::atomic::{AtomicUsize, Ordering};

use xpay_db::{connect, Database};
use xpay_domain::{Bucket, SettlementCommand, SettlementLeg, SYSTEM_TREASURY};

const ASSET: &str = "USDS";

async fn sqlite_db() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("sqlite://{}/ten.db?mode=rwc", dir.path().display());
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

/// PostgreSQL side of one test: a private database, dropped afterwards.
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
        "xpay_tenancy_{}_{}",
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
// Activation creates the personal tenant with an owner membership
// ---------------------------------------------------------------------------

#[tokio::test]
async fn activation_creates_personal_tenant_with_owner_membership() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "owner@example.com").await;
        let personal = Database::personal_tenant_id(&uid);
        assert_eq!(tenant, personal, "activation reports the personal tenant");

        let t = db
            .get_tenant(&personal)
            .await
            .expect("tenant lookup")
            .expect("tenant row");
        assert_eq!(t.status, "active");
        assert_eq!(t.plan, "free");

        let m = db
            .get_membership(&personal, &uid)
            .await
            .expect("membership lookup")
            .expect("membership row");
        assert_eq!(m.role, "owner");
        assert_eq!(m.status, "active");

        // Wallet carries the same tenant.
        let w = db
            .get_wallet_by_id(&_wid, &personal)
            .await
            .expect("wallet")
            .expect("wallet row");
        assert_eq!(w.tenant_id, personal);

        // Default tenant resolves to the personal tenant.
        let default = db
            .default_tenant_for_user(&uid)
            .await
            .expect("default")
            .expect("a default tenant");
        assert_eq!(default, personal);

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Cross-tenant reads are hidden (None / NotFound), never leaked
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cross_tenant_reads_are_hidden() {
    for_each_engine(|db| async move {
        let (uid_a, wid_a, tid_a) = provision(&db, "a@example.com").await;
        let (_uid_b, _wid_b, tid_b) = provision(&db, "b@example.com").await;
        assert_ne!(tid_a, tid_b, "two users, two personal tenants");

        let dep = db
            .create_deposit(&tid_a, &uid_a, "REF-A", 100, ASSET)
            .await
            .expect("deposit");
        assert_eq!(dep.tenant_id, tid_a);

        // Same tenant sees it…
        let seen = db
            .get_deposit(&dep.id, &tid_a)
            .await
            .expect("read")
            .expect("own tenant sees the deposit");
        assert_eq!(seen.id, dep.id);
        // …the other tenant does not (existence hidden).
        assert!(
            db.get_deposit(&dep.id, &tid_b)
                .await
                .expect("read")
                .is_none(),
            "cross-tenant deposit must read as None"
        );
        // Cancel from the other tenant must not find (or mutate) it.
        assert!(
            db.cancel_deposit(&dep.id, &tid_b).await.is_err(),
            "cross-tenant cancel must fail"
        );
        let after = db
            .get_deposit(&dep.id, &tid_a)
            .await
            .expect("read")
            .expect("still there");
        assert_eq!(
            after.status, dep.status,
            "status untouched by foreign cancel"
        );

        // Wallets: B cannot read A's wallet even knowing the id.
        assert!(
            db.get_wallet_by_id(&wid_a, &tid_b)
                .await
                .expect("read")
                .is_none(),
            "cross-tenant wallet must read as None"
        );
        assert!(
            db.get_wallet_by_user(&uid_a, &tid_b)
                .await
                .expect("read")
                .is_none(),
            "A's wallet must not surface under B's tenant"
        );

        // Statements: B's statement of A's user is empty under B's tenant.
        let leaked = db
            .ledger_entries_for_user(&tid_b, &uid_a, 100)
            .await
            .expect("statement");
        assert!(leaked.is_empty(), "no cross-tenant statement rows");

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Onboarding: a second tenant with owner membership
// ---------------------------------------------------------------------------

#[tokio::test]
async fn create_tenant_grants_owner_and_lists_memberships() {
    for_each_engine(|db| async move {
        let (uid, _wid, personal) = provision(&db, "multi@example.com").await;

        let second = db
            .create_tenant("tenant-second", "second-saas", "Second SaaS", &uid)
            .await
            .expect("create second tenant");
        assert_eq!(second.id, "tenant-second");

        let m = db
            .get_membership("tenant-second", &uid)
            .await
            .expect("membership")
            .expect("owner membership");
        assert_eq!(m.role, "owner");
        assert_eq!(m.status, "active");

        let list = db.list_memberships(&uid).await.expect("list");
        assert_eq!(list.len(), 2, "personal + second");
        assert!(list.iter().any(|(_, t)| t.id == personal));
        assert!(list.iter().any(|(_, t)| t.id == "tenant-second"));

        let members = db
            .list_tenant_members("tenant-second")
            .await
            .expect("members");
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].1, "multi@example.com");

        // Duplicate slug is a conflict, not a second tenant.
        assert!(
            db.create_tenant("tenant-dup", "second-saas", "Dup", &uid)
                .await
                .is_err(),
            "duplicate slug must be rejected"
        );

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// Settlement: cross-tenant wallet writes rejected; keys don't cross
// ---------------------------------------------------------------------------

fn credit_cmd(key: &str, wallet: &str, user: &str, amount: i64) -> SettlementCommand {
    SettlementCommand {
        idempotency_key: key.into(),
        command_type: "deposit_credit".into(),
        legs: vec![
            SettlementLeg {
                account_id: wallet.into(),
                user_id: Some(user.into()),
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
    }
}

#[tokio::test]
async fn cross_tenant_posting_rejected_and_keys_do_not_cross() {
    for_each_engine(|db| async move {
        let (uid_a, wid_a, tid_a) = provision(&db, "post-a@example.com").await;
        let (_uid_b, _wid_b, tid_b) = provision(&db, "post-b@example.com").await;

        // B cannot post a credit against A's wallet, even with B's own tenant.
        let err = db
            .post_settlement(&tid_b, &credit_cmd("key-guard", &wid_a, &uid_a, 100))
            .await
            .expect_err("cross-tenant wallet posting must fail");
        assert!(
            err.to_string().to_lowercase().contains("not found")
                || err.to_string().to_lowercase().contains("denied"),
            "expected not-found/denied, got: {err}"
        );

        // A posts against her own wallet — allowed.
        let out = db
            .post_settlement(&tid_a, &credit_cmd("key-own", &wid_a, &uid_a, 100))
            .await
            .expect("own-tenant posting");
        assert!(out.first_post);

        // Replaying A's exact command (A's wallet) under B's tenant is
        // denied outright — the wallet guard fires first; either denial is
        // fine as long as no stored result leaks.
        let err = db
            .post_settlement(&tid_b, &credit_cmd("key-own", &wid_a, &uid_a, 100))
            .await
            .expect_err("cross-tenant key replay must fail");
        assert!(
            matches!(
                err,
                xpay_db::DbError::Domain(xpay_domain::DomainError::IdempotencyConflict)
            ) || matches!(
                err,
                xpay_db::DbError::Domain(xpay_domain::DomainError::NotFound)
            ),
            "expected IdempotencyConflict or NotFound, got: {err}"
        );

        // Key isolation itself: A posts against a synthetic account (no
        // wallet row, so the wallet guard passes), then B replays the
        // byte-identical command under B's tenant. Payloads match — only the
        // tenant check can reject it, and it must never return A's result.
        let synth = credit_cmd("key-synth", "phantom-account", &uid_a, 50);
        let first = db
            .post_settlement(&tid_a, &synth)
            .await
            .expect("synthetic posting under A");
        assert!(first.first_post);
        let err = db
            .post_settlement(&tid_b, &synth)
            .await
            .expect_err("identical key under B must conflict");
        assert!(
            matches!(
                err,
                xpay_db::DbError::Domain(xpay_domain::DomainError::IdempotencyConflict)
            ),
            "expected IdempotencyConflict, got: {err}"
        );

        // Ledger entries of A's posting are tagged with A's tenant only.
        let entries_a = db
            .ledger_entries_for_user(&tid_a, &uid_a, 100)
            .await
            .expect("statement a");
        assert!(!entries_a.is_empty());
        assert!(entries_a.iter().all(|e| e.tenant_id == tid_a));
        let entries_b = db
            .ledger_entries_for_user(&tid_b, &uid_a, 100)
            .await
            .expect("statement b");
        assert!(entries_b.is_empty());

        db.close().await;
    })
    .await;
}

// ---------------------------------------------------------------------------
// 0004 backfill: pre-tenancy rows move into personal tenants
// ---------------------------------------------------------------------------

#[tokio::test]
async fn backfill_assigns_pre_tenancy_rows_to_personal_tenants() {
    // This test needs an UNMIGRATED database (0001–0003 only, then 0004 on
    // top), so it cannot reuse for_each_engine's pre-migrated fixture.
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("sqlite://{}/backfill.db?mode=rwc", dir.path().display());
    let db = connect(&url).await.expect("connect");
    run_backfill_flow(&db).await;
    db.close().await;

    // Same flow on PostgreSQL when configured.
    let Some(base_url) = pg_url() else {
        return;
    };
    let name = format!(
        "xpay_backfill_{}_{}",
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
            .expect("create backfill db");
        admin.close().await;
    }
    let pool = connect_pg(&base_url, &name)
        .await
        .expect("connect backfill db");
    let db = Database::Postgres(pool);
    run_backfill_flow(&db).await;
    db.close().await;
    drop_pg_database(&base_url, &name).await;
}

async fn run_backfill_flow(db: &Database) {
    // Pre-tenancy database: apply only 0001–0003, seed a user with a wallet
    // (schema has no tenant_id yet), then run the full migrator — 0001–0003
    // are checksum-skipped, 0004 backfills.
    let dir = tempfile::tempdir().expect("mig dir");
    let full_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    for name in ["0001_init.sql", "0002_identity.sql", "0003_ledger.sql"] {
        std::fs::copy(full_dir.join(name), dir.path().join(name)).expect("copy migration");
    }

    let pre = sqlx::migrate::Migrator::new(dir.path())
        .await
        .expect("pre migrator");
    match db {
        Database::Sqlite(pool) => pre.run(pool).await.expect("run pre"),
        Database::Postgres(pool) => pre.run(pool).await.expect("run pre"),
    }

    // Seed one user + wallet directly (pre-tenancy shape).
    let (user, confirm) = db
        .register_user(
            "legacy@example.com",
            "password1",
            None,
            xpay_domain::Role::Customer,
        )
        .await
        .expect("register");
    let (_u, _activate) = db.confirm_registration(&confirm).await.expect("confirm");
    let now = chrono::Utc::now().to_rfc3339();
    let wallet_id = "legacy-wallet-1";
    match db {
        Database::Sqlite(pool) => {
            sqlx::query(
                "INSERT INTO wallets (id, user_id, status, created_at) VALUES (?, ?, 'active', ?)",
            )
            .bind(wallet_id)
            .bind(&user.id)
            .bind(&now)
            .execute(pool)
            .await
            .expect("seed wallet");
            sqlx::query(
                "INSERT INTO deposits (id, user_id, status, reference, amount, currency, created_at, updated_at) \
                 VALUES ('legacy-dep-1', ?, 'CREATED', 'LEGACY-1', 42, 'USDS', ?, ?)",
            )
            .bind(&user.id)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .expect("seed deposit");
        }
        Database::Postgres(pool) => {
            sqlx::query(
                "INSERT INTO wallets (id, user_id, status, created_at) VALUES ($1, $2, 'active', $3)",
            )
            .bind(wallet_id)
            .bind(&user.id)
            .bind(&now)
            .execute(pool)
            .await
            .expect("seed wallet");
            sqlx::query(
                "INSERT INTO deposits (id, user_id, status, reference, amount, currency, created_at, updated_at) \
                 VALUES ('legacy-dep-1', $1, 'CREATED', 'LEGACY-1', 42, 'USDS', $2, $3)",
            )
            .bind(&user.id)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .expect("seed deposit");
        }
    }

    // Full migration applies 0004 on top.
    let full = sqlx::migrate::Migrator::new(full_dir.clone())
        .await
        .expect("full migrator");
    match db {
        Database::Sqlite(pool) => full.run(pool).await.expect("apply 0004"),
        Database::Postgres(pool) => full.run(pool).await.expect("apply 0004"),
    }

    let personal = Database::personal_tenant_id(&user.id);
    let w = db
        .get_wallet_by_id(wallet_id, &personal)
        .await
        .expect("read")
        .expect("backfilled wallet under personal tenant");
    assert_eq!(w.tenant_id, personal);

    let dep = db
        .get_deposit("legacy-dep-1", &personal)
        .await
        .expect("read")
        .expect("backfilled deposit under personal tenant");
    assert_eq!(dep.tenant_id, personal);

    let m = db
        .get_membership(&personal, &user.id)
        .await
        .expect("membership")
        .expect("backfilled owner membership");
    assert_eq!(m.role, "owner");
    assert_eq!(m.status, "active");
}

// ---------------------------------------------------------------------------
// Phase 03 slice 4: KYC submit/decision + audited freeze/recovery (db level)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn kyc_submit_decision_and_risk_events() {
    for_each_engine(|db| async move {
        let (uid, _wid, tenant) = provision(&db, "kyc@example.com").await;

        assert!(db.submit_kyc(&tenant, &uid).await.expect("submit"));
        assert_eq!(
            db.kyc_status(&uid).await.expect("status").as_deref(),
            Some("pending")
        );
        assert!(
            !db.submit_kyc(&tenant, &uid).await.expect("second submit"),
            "already pending must not resubmit"
        );

        assert!(
            db.set_kyc_decision(&tenant, &uid, "approved", "docs ok", "op-1")
                .await
                .expect("decision"),
            "pending decision must apply"
        );
        assert_eq!(
            db.kyc_status(&uid).await.expect("status").as_deref(),
            Some("approved")
        );
        assert!(
            !db.submit_kyc(&tenant, &uid)
                .await
                .expect("submit after approve"),
            "approved users cannot resubmit"
        );
        let events = db.list_risk_events(&tenant, 10).await.expect("events");
        assert!(
            events.iter().any(|e| e.action == "kyc_submit")
                && events.iter().any(|e| e.action == "kyc_decision"),
            "both actions audited: {events:?}"
        );
        db.close().await;
    })
    .await;
}
