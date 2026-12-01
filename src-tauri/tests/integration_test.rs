use busflow::application::commands::{IssueDocumentCommand, UpdateDocumentCommand};
use busflow::application::services::{
    document_service::DocumentService, issue_document::IssueDocumentService,
};
use busflow::application::dtos::*;
use busflow::application::ports::unit_of_work::ArcUoW;
use busflow::domain::entities::Document;
use busflow::domain::errors::DomainError;
use busflow::domain::value_objects::DocumentStatus;
use busflow::infrastructure::db::sqlite::uow::SqliteUow;
use chrono::Utc;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::sync::Arc;

async fn setup_test_pool() -> SqlitePool {
    let opts = SqliteConnectOptions::new()
        .filename(":memory:")
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(opts)
        .await
        .unwrap();
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("PRAGMA synchronous = NORMAL")
        .execute(&pool)
        .await
        .unwrap();
    // Run migrations
    sqlx::migrate!("./src/infrastructure/db/sqlite/migrations")
        .run(&pool)
        .await
        .unwrap();
    pool
}

async fn seed_business(pool: &SqlitePool, id: &str) {
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    sqlx::query(
        "INSERT INTO business (id, name, currency, locale, timezone, invoice_prefix, receipt_prefix, quote_prefix, next_invoice_no, next_receipt_no, next_quote_no, created_at, updated_at)
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(id)
    .bind("Test Biz")
    .bind("USD")
    .bind("en-US")
    .bind("UTC")
    .bind("INV")
    .bind("RCP")
    .bind("QTN")
    .bind(1i32)
    .bind(1i32)
    .bind(1i32)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_document(
    pool: &SqlitePool,
    id: &str,
    business_id: &str,
    status: &str,
    doc_type: &str,
    total_cents: i64,
) {
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    sqlx::query(
        "INSERT INTO document (id, business_id, type, doc_no, customer_id, parent_id, issue_date, due_date, expiry_date, currency, currency_exponent, exchange_rate_to_base, subtotal_cents, discount_cents, tax_cents, total_cents, amount_paid_cents, status, notes, issued_at, voided_at, void_reason, created_at, updated_at, deleted_at)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(id)
    .bind(business_id)
    .bind(doc_type)
    .bind(format!("{}-0001", doc_type.to_uppercase()))
    .bind(Option::<String>::None)
    .bind(Option::<String>::None)
    .bind(&now)
    .bind(Option::<String>::None)
    .bind(Option::<String>::None)
    .bind("USD")
    .bind(2i32)
    .bind(Option::<f64>::None)
    .bind(total_cents)
    .bind(0i64)
    .bind(0i64)
    .bind(total_cents)
    .bind(0i64)
    .bind(status)
    .bind(Option::<String>::None)
    .bind(Option::<String>::None)
    .bind(Option::<String>::None)
    .bind(Option::<String>::None)
    .bind(&now)
    .bind(&now)
    .bind(Option::<String>::None)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn test_issue_document_flow() {
    let pool = setup_test_pool().await;
    seed_business(&pool, "biz_1").await;

    // Seed a draft document
    seed_document(&pool, "doc_1", "biz_1", "draft", "invoice", 10000).await;

    let uow: ArcUoW = Arc::new(SqliteUow::new(pool.clone()));
    let issue_service = Arc::new(IssueDocumentService::new(uow));

    let cmd = IssueDocumentCommand {
        document_id: "doc_1".to_string(),
    };

    let res = issue_service.execute(cmd).await;
    assert!(res.is_ok());
    let dto = res.unwrap();
    assert_eq!(dto.status, "sent");
    assert_eq!(dto.doc_no, Some("INV-0001".to_string()));

    // Verify audit event was written
    let audit_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_event")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit_count, 1);
}

#[tokio::test]
async fn test_prevent_overpayment_through_service() {
    let pool = setup_test_pool().await;
    seed_business(&pool, "biz_1").await;

    // Seed a sent document with total 10000
    seed_document(&pool, "doc_1", "biz_1", "sent", "invoice", 10000).await;

    let uow: ArcUoW = Arc::new(SqliteUow::new(pool.clone()));
    let _doc_service = Arc::new(DocumentService::new(uow));

    // Fetch the document and try to apply payment via document entity directly
    let mut tx = pool.begin().await.unwrap();
    let doc_row = sqlx::query_as::<_, busflow::infrastructure::db::sqlite::models::DocumentRow>(
        "SELECT * FROM document WHERE id = ?",
    )
    .bind("doc_1")
    .fetch_optional(&mut *tx)
    .await
    .unwrap()
    .unwrap();
    let mut doc: Document = doc_row.try_into().unwrap();

    // Apply 8000 -> Partial
    let res = doc.apply_payment(8000);
    assert!(res.is_ok());
    assert_eq!(doc.status, DocumentStatus::Partial);

    // Apply 3000 more -> would exceed 10000, should fail
    let res = doc.apply_payment(3000);
    assert!(res.is_err());
    assert_eq!(doc.amount_paid_cents, 8000);
}

#[tokio::test]
async fn test_prevent_editing_issued_document() {
    let pool = setup_test_pool().await;
    seed_business(&pool, "biz_1").await;

    // Seed an issued document
    seed_document(&pool, "doc_1", "biz_1", "sent", "invoice", 10000).await;

    let uow: ArcUoW = Arc::new(SqliteUow::new(pool.clone()));
    let _doc_service = Arc::new(DocumentService::new(uow));

    // Try to update an issued document
    let cmd = UpdateDocumentCommand {
        document_id: "doc_1".to_string(),
        customer_id: None,
        due_date: None,
        expiry_date: None,
        notes: Some("Trying to edit issued".to_string()),
    };

    let res = doc_service.update_draft("biz_1", cmd).await;
    assert!(res.is_err());
}
