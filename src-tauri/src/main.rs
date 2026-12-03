#![allow(clippy::too_many_arguments)]

use ledgr::application::commands::{
    CreateBackupCommand, CreateBusinessCommand, CreateCustomerCommand, CreateDocumentCommand,
    CreateLineItemCommand, CreateProductCommand, IssueDocumentCommand, PostPaymentCommand,
    RecordStockMovementCommand, RestoreBackupCommand, ReversePaymentCommand,
    ReverseStockMovementCommand, SetupBusinessCommand, SearchCommand, UpdateBusinessCommand,
    UpdateCustomerCommand, UpdateDocumentCommand, UpdateProductCommand, VoidDocumentCommand,
};
use ledgr::application::dtos::{
    BusinessDto, CustomerDto, DocumentDto, DocumentTraceDto, LineItemDto, PaymentDto,
    ProductDto, ProductTraceEventDto, SearchResultDto, StockMovementDto, TimelineEventDto,
};
use ledgr::application::services::{
    customer_service::CustomerService, document_service::DocumentService,
    issue_document::IssueDocumentService, post_payment::PostPaymentService,
    product_service::ProductService, search_service::SearchService,
    stock_service::StockService, trace_service::TraceService,
};
use ledgr::application::ports::unit_of_work::ArcUoW;
use ledgr::domain::value_objects::{DocumentType, PrefixedId};
use ledgr::domain::ports::{BackupService, PdfService};
use ledgr::infrastructure::backup::BackupServiceImpl;
use ledgr::infrastructure::db::sqlite::{create_pool, run_migrations};
use ledgr::infrastructure::db::sqlite::uow::SqliteUow;
use ledgr::infrastructure::pdf::PdfAdapter;
use ledgr::presentation::tauri_commands::AppState;
use chrono::Utc;
use sqlx::SqlitePool;
use tauri::Manager;
use std::sync::{Arc, RwLock};
use tokio::runtime::Runtime;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            std::fs::create_dir_all(&app_dir).expect("failed to create app data dir");
            let db_path = app_dir.join("ledgr.db");
            let db_path_str = db_path.to_string_lossy().to_string();

            let db_path_str = std::env::var("LEDGR_DB_PATH").unwrap_or(db_path_str);

            // Create a Tokio runtime for async setup operations.
            // Tauri's setup hook is synchronous, so Handle::current() would panic.
            let rt = Runtime::new().expect("failed to create Tokio runtime");
            let pool = rt
                .block_on(create_pool(&db_path_str))
                .expect("failed to open SQLite database");
            rt.block_on(run_migrations(&pool))
                .expect("failed to run migrations");
            // Keep the runtime alive for any background tasks spawned by the pool.
            std::mem::forget(rt);

            let uow: ArcUoW = Arc::new(SqliteUow::new(pool.clone()));
            let pdf_adapter = Arc::new(PdfAdapter::new());
            let backup_service = Arc::new(BackupServiceImpl::new());

            let issue_service = Arc::new(IssueDocumentService::new(uow.clone()));
            let post_payment_service = Arc::new(PostPaymentService::new(uow.clone()));
            let customer_service = Arc::new(CustomerService::new(uow.clone()));
            let product_service = Arc::new(ProductService::new(uow.clone()));
            let document_service = Arc::new(DocumentService::new(uow.clone()));
            let trace_service = Arc::new(TraceService::new(uow.clone()));
            let search_service = Arc::new(SearchService::new(uow.clone()));
            let stock_service = Arc::new(StockService::new(uow.clone()));

            app.manage(issue_service);
            app.manage(post_payment_service);
            app.manage(customer_service);
            app.manage(product_service);
            app.manage(document_service);
            app.manage(trace_service);
            app.manage(search_service);
            app.manage(stock_service);
            app.manage(pdf_adapter);
            app.manage(backup_service);
            app.manage(pool.clone());

            app.manage(AppState {
                business_id: RwLock::new(String::new()),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Business
            create_business,
            get_business,
            setup_complete,
            update_business,
            // Customers
            list_customers,
            create_customer,
            update_customer,
            delete_customer,
            get_customer_walkin,
            customer_balance,
            // Products
            list_products,
            create_product,
            update_product,
            delete_product,
            recompute_product_stock,
            // Documents
            list_documents,
            create_document,
            add_line_item,
            update_document,
            issue_document,
            void_document,
            get_document,
            list_outstanding_invoices,
            // Payments
            post_payment,
            reverse_payment,
            list_payments_for_document,
            // Stock
            list_stock_for_product,
            record_stock_movement,
            reverse_stock_movement,
            product_trace,
            // Trace
            trace_document,
            customer_timeline,
            // Search
            search,
            // PDF
            render_document_pdf,
            // Backup
            create_backup,
            restore_backup,
            // Settings
            get_settings,
            set_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ── Command handlers (thin presentation layer) ──────────────────────────

#[tauri::command]
async fn create_business(
    _payload: CreateBusinessCommand,
) -> Result<BusinessDto, String> {
    Err("Use setup flow to create a business".into())
}

#[tauri::command]
async fn get_business(_app: tauri::State<'_, AppState>) -> Result<BusinessDto, String> {
    Err("Use get_settings".into())
}

#[tauri::command]
async fn update_business(
    _app: tauri::State<'_, AppState>,
    _payload: UpdateBusinessCommand,
) -> Result<BusinessDto, String> {
    Err("Not implemented in v0.1 slice".into())
}

#[tauri::command]
async fn setup_complete(
    app: tauri::State<'_, AppState>,
    pool: tauri::State<'_, SqlitePool>,
    payload: SetupBusinessCommand,
) -> Result<BusinessDto, String> {
    let business_id = PrefixedId::new_document().as_str().replace("doc_", "biz_");
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

    // Insert business row
    sqlx::query(
        "INSERT INTO business (id, name, currency, locale, timezone, address_line1, phone, email,
         invoice_prefix, receipt_prefix, quote_prefix, next_invoice_no, next_receipt_no, next_quote_no,
         created_at, updated_at)
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(&business_id)
    .bind(&payload.name)
    .bind(&payload.currency)
    .bind(&payload.locale)
    .bind(&payload.timezone)
    .bind(&payload.address_line1)
    .bind(&payload.phone)
    .bind(&payload.email)
    .bind("INV")
    .bind("RCP")
    .bind("QTN")
    .bind(1i32)
    .bind(1i32)
    .bind(1i32)
    .bind(&now)
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    // Insert walk-in customer
    let walkin_id = PrefixedId::new_customer().as_str().to_string();
    sqlx::query(
        "INSERT INTO customer (id, business_id, name, is_walkin, created_at, updated_at)
         VALUES (?,?,?,?,?,?)",
    )
    .bind(&walkin_id)
    .bind(&business_id)
    .bind("Walk-in customer")
    .bind(1i32)
    .bind(&now)
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    // Set active business context
    *app.business_id.write().unwrap() = business_id.clone();

    Ok(BusinessDto {
        id: business_id,
        name: payload.name,
        currency: payload.currency,
        currency_exponent: 2,
        locale: payload.locale,
        timezone: payload.timezone,
        invoice_prefix: "INV".to_string(),
        receipt_prefix: "RCP".to_string(),
        quote_prefix: "QTN".to_string(),
        next_invoice_no: 1,
        next_receipt_no: 1,
        next_quote_no: 1,
    })
}

#[tauri::command]
async fn list_customers(
    service: tauri::State<'_, CustomerService>,
    app: tauri::State<'_, AppState>,
) -> Result<Vec<CustomerDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.list(&bid).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_customer(
    service: tauri::State<'_, CustomerService>,
    app: tauri::State<'_, AppState>,
    payload: CreateCustomerCommand,
) -> Result<CustomerDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_customer(
    service: tauri::State<'_, CustomerService>,
    app: tauri::State<'_, AppState>,
    payload: UpdateCustomerCommand,
) -> Result<CustomerDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_customer(
    service: tauri::State<'_, CustomerService>,
    app: tauri::State<'_, AppState>,
    customer_id: String,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service.soft_delete(&bid, &customer_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_customer_walkin(
    app: tauri::State<'_, AppState>,
    pool: tauri::State<'_, SqlitePool>,
) -> Result<Option<CustomerDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    if bid.is_empty() {
        return Ok(None);
    }

    type CustomerRow = (String, String, Option<String>, Option<String>, Option<String>, String, String, Option<String>);
    let row: Option<CustomerRow> = sqlx::query_as(
        "SELECT id, name, phone, email, whatsapp, created_at, updated_at, deleted_at
         FROM customer WHERE business_id = ? AND is_walkin = 1 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(&bid)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(row.map(|(id, name, phone, email, whatsapp, created_at, updated_at, deleted_at)| {
        CustomerDto {
            id,
            name,
            phone,
            whatsapp,
            email,
            is_walkin: true,
            balance_cents: 0,
            created_at,
            updated_at,
            deleted_at,
        }
    }))
}

#[tauri::command]
async fn customer_balance(
    app: tauri::State<'_, AppState>,
    pool: tauri::State<'_, SqlitePool>,
    customer_id: String,
) -> Result<i64, String> {
    let bid = app.business_id.read().unwrap().clone();
    if bid.is_empty() {
        return Ok(0);
    }

    let owed: Option<i64> = sqlx::query_scalar(
        "SELECT owed_cents FROM v_outstanding WHERE business_id = ? AND customer_id = ?",
    )
    .bind(&bid)
    .bind(&customer_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(owed.unwrap_or(0))
}

#[tauri::command]
async fn list_products(
    service: tauri::State<'_, ProductService>,
    app: tauri::State<'_, AppState>,
    include_inactive: Option<bool>,
) -> Result<Vec<ProductDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .list(&bid, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_product(
    service: tauri::State<'_, ProductService>,
    app: tauri::State<'_, AppState>,
    payload: CreateProductCommand,
) -> Result<ProductDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_product(
    service: tauri::State<'_, ProductService>,
    app: tauri::State<'_, AppState>,
    payload: UpdateProductCommand,
) -> Result<ProductDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_product(
    service: tauri::State<'_, ProductService>,
    app: tauri::State<'_, AppState>,
    product_id: String,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service.soft_delete(&bid, &product_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn recompute_product_stock(
    service: tauri::State<'_, ProductService>,
    app: tauri::State<'_, AppState>,
    product_id: String,
) -> Result<f64, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .recompute_stock(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_documents(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    doc_type: Option<String>,
) -> Result<Vec<DocumentDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    let dt = doc_type.as_deref().and_then(|s| match s {
        "quotation" => Some(DocumentType::Quotation),
        "invoice" => Some(DocumentType::Invoice),
        "receipt" => Some(DocumentType::Receipt),
        _ => None,
    });
    service.list(&bid, dt).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_outstanding_invoices(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
) -> Result<Vec<DocumentDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.list_outstanding_invoices(&bid).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_document(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    payload: CreateDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create_draft(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_line_item(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    document_id: String,
    payload: CreateLineItemCommand,
) -> Result<LineItemDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = bid;
    service
        .add_line_item(&bid, &document_id, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_document(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    payload: UpdateDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update_draft(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn issue_document(
    service: tauri::State<'_, IssueDocumentService>,
    payload: IssueDocumentCommand,
) -> Result<DocumentDto, String> {
    service.execute(payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn void_document(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    payload: VoidDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.void_document(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_document(
    service: tauri::State<'_, DocumentService>,
    app: tauri::State<'_, AppState>,
    document_id: String,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.get(&bid, &document_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn post_payment(
    service: tauri::State<'_, PostPaymentService>,
    _app: tauri::State<'_, AppState>,
    payload: PostPaymentCommand,
) -> Result<(), String> {
    service.execute(payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn reverse_payment(
    pool: tauri::State<'_, SqlitePool>,
    payload: ReversePaymentCommand,
) -> Result<(), String> {
    // Find the original payment
    let payment: Option<(String, Option<String>, i64, String, Option<String>)> = sqlx::query_as(
        "SELECT id, document_id, amount_cents, method, reversed_at FROM payment WHERE id = ?",
    )
    .bind(&payload.payment_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    let (pay_id, doc_id, amount, method, reversed_at) =
        payment.ok_or_else(|| format!("Payment not found: {}", payload.payment_id))?;

    if reversed_at.is_some() {
        return Err("Payment already reversed".into());
    }

    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let reversal_id = PrefixedId::new_payment().as_str().to_string();

    // Insert reversal payment (negative amount)
    sqlx::query(
        "INSERT INTO payment (id, business_id, document_id, amount_cents, method, method_note,
         paid_at, reversed_by_id, reversed_at, reversed_reason, created_at)
         VALUES (?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(&reversal_id)
    .bind("") // business_id - we don't have it here, use empty
    .bind(doc_id.as_deref())
    .bind(-amount.abs())
    .bind(&method)
    .bind(Some(&format!("Reversal of {}", payload.reason)))
    .bind(&now)
    .bind(Some(&pay_id))
    .bind(Some(&now))
    .bind(Some(&payload.reason))
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    // Mark original payment as reversed
    sqlx::query(
        "UPDATE payment SET reversed_by_id = ?, reversed_at = ?, reversed_reason = ? WHERE id = ?",
    )
    .bind(&reversal_id)
    .bind(&now)
    .bind(Some(&payload.reason))
    .bind(&pay_id)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    // Recompute document amount_paid from non-reversed payments
    if let Some(doc_id_val) = doc_id.as_deref() {
        let total_paid: Option<i64> = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount_cents), 0) FROM payment
             WHERE document_id = ? AND reversed_at IS NULL",
        )
        .bind(doc_id_val)
        .fetch_one(&*pool)
        .await
        .map_err(|e| e.to_string())?;

        let paid = total_paid.unwrap_or(0);

        // Get document total to determine status
        let doc_total: Option<(i64, String)> = sqlx::query_as(
            "SELECT total_cents, status FROM document WHERE id = ?",
        )
        .bind(doc_id_val)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| e.to_string())?;

        if let Some((total, status)) = doc_total {
            let new_status = if paid >= total {
                "paid"
            } else if paid > 0 {
                "partial"
            } else {
                "sent"
            };

            // Only update if status actually changes
            if status != new_status {
                sqlx::query(
                    "UPDATE document SET amount_paid_cents = ?, status = ?, updated_at = ? WHERE id = ?",
                )
                .bind(paid)
                .bind(new_status)
                .bind(&now)
                .bind(doc_id_val)
                .execute(&*pool)
                .await
                .map_err(|e| e.to_string())?;
            } else {
                sqlx::query(
                    "UPDATE document SET amount_paid_cents = ?, updated_at = ? WHERE id = ?",
                )
                .bind(paid)
                .bind(&now)
                .bind(doc_id_val)
                .execute(&*pool)
                .await
                .map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(())
}

#[tauri::command]
async fn list_payments_for_document(
    pool: tauri::State<'_, SqlitePool>,
    document_id: String,
) -> Result<Vec<PaymentDto>, String> {
    type PaymentRow = (String, Option<String>, Option<String>, Option<String>, i64, String, Option<String>, String, Option<String>, String);
    let rows: Vec<PaymentRow> = sqlx::query_as(
        "SELECT id, document_id, receipt_id, customer_id, amount_cents, method,
               method_note, paid_at, reversed_at, created_at
         FROM payment WHERE document_id = ?
         ORDER BY paid_at DESC",
    )
    .bind(&document_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows
        .into_iter()
        .map(
            |(id, document_id, receipt_id, customer_id, amount_cents, method, method_note,
               paid_at, reversed_at, created_at)| PaymentDto {
                id,
                document_id,
                receipt_id,
                customer_id,
                amount_cents,
                method,
                method_note,
                paid_at,
                reversed_at,
                created_at,
            },
        )
        .collect())
}

#[tauri::command]
async fn list_stock_for_product(
    service: tauri::State<'_, StockService>,
    app: tauri::State<'_, AppState>,
    product_id: String,
) -> Result<Vec<StockMovementDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .list_for_product(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn record_stock_movement(
    service: tauri::State<'_, StockService>,
    app: tauri::State<'_, AppState>,
    payload: RecordStockMovementCommand,
) -> Result<StockMovementDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .record_movement(&bid, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn reverse_stock_movement(
    service: tauri::State<'_, StockService>,
    app: tauri::State<'_, AppState>,
    payload: ReverseStockMovementCommand,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .reverse_movement(&bid, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn product_trace(
    service: tauri::State<'_, TraceService>,
    app: tauri::State<'_, AppState>,
    product_id: String,
) -> Result<Vec<ProductTraceEventDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .product_trace(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn trace_document(
    service: tauri::State<'_, TraceService>,
    app: tauri::State<'_, AppState>,
    document_id: String,
) -> Result<DocumentTraceDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .trace_document(&bid, &document_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn customer_timeline(
    service: tauri::State<'_, TraceService>,
    app: tauri::State<'_, AppState>,
    customer_id: String,
) -> Result<Vec<TimelineEventDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .customer_timeline(&bid, &customer_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search(
    service: tauri::State<'_, SearchService>,
    app: tauri::State<'_, AppState>,
    payload: SearchCommand,
) -> Result<Vec<SearchResultDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.search(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn render_document_pdf(
    _app: tauri::State<'_, AppState>,
    service: tauri::State<'_, DocumentService>,
    pdf: tauri::State<'_, PdfAdapter>,
    document_id: String,
) -> Result<Vec<u8>, String> {
    let doc = service
        .get_document_entity(&document_id)
        .await
        .map_err(|e| e.to_string())?;
    let pdf_bytes = pdf
        .render_document(&doc)
        .await
        .map_err(|e| e.to_string())?;
    Ok(pdf_bytes)
}

#[tauri::command]
async fn create_backup(
    _app: tauri::State<'_, AppState>,
    service: tauri::State<'_, BackupServiceImpl>,
    payload: CreateBackupCommand,
) -> Result<String, String> {
    service
        .create_backup(&payload.passphrase, &payload.destination)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn restore_backup(
    _app: tauri::State<'_, AppState>,
    service: tauri::State<'_, BackupServiceImpl>,
    payload: RestoreBackupCommand,
) -> Result<bool, String> {
    service
        .restore_backup(&payload.archive_path, &payload.passphrase)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_settings(
    app: tauri::State<'_, AppState>,
    pool: tauri::State<'_, SqlitePool>,
) -> Result<BusinessDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    if bid.is_empty() {
        return Err("No active business".into());
    }

    let row: Option<(String, String, String, String, String, String, String, i32, i32, i32, i32)> =
        sqlx::query_as(
            "SELECT name, currency, locale, timezone, invoice_prefix, receipt_prefix, quote_prefix,
                   currency_exponent, next_invoice_no, next_receipt_no, next_quote_no
             FROM business WHERE id = ?",
        )
        .bind(&bid)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    let (name, currency, locale, timezone, invoice_prefix, receipt_prefix, quote_prefix,
          currency_exponent, next_invoice_no, next_receipt_no, next_quote_no) =
        row.ok_or_else(|| format!("Business not found: {bid}"))?;

    Ok(BusinessDto {
        id: bid,
        name,
        currency,
        currency_exponent,
        locale,
        timezone,
        invoice_prefix,
        receipt_prefix,
        quote_prefix,
        next_invoice_no,
        next_receipt_no,
        next_quote_no,
    })
}

#[tauri::command]
async fn set_setting(
    _app: tauri::State<'_, AppState>,
    _key: String,
    _value: String,
) -> Result<(), String> {
    Ok(())
}

fn main() {
    run();
}
