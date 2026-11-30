#![allow(clippy::too_many_arguments)]

use busflow::application::services::{
    customer_service::CustomerService, document_service::DocumentService,
    issue_document::IssueDocumentService, post_payment::PostPaymentService,
    product_service::ProductService, search_service::SearchService,
    stock_service::StockService, trace_service::TraceService,
};
use busflow::application::ports::unit_of_work::ArcUoW;
use busflow::infrastructure::backup::BackupServiceImpl;
use busflow::infrastructure::db::sqlite::{create_pool, run_migrations};
use busflow::infrastructure::db::sqlite::uow::SqliteUow;
use busflow::infrastructure::pdf::PdfAdapter;
use busflow::presentation::tauri_commands::*;
use tauri::Manager;
use std::sync::RwLock;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            // --- Database initialization ---
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            std::fs::create_dir_all(&app_dir).expect("failed to create app data dir");
            let db_path = app_dir.join("busflow.db");
            let db_path_str = db_path.to_string_lossy().to_string();

            // Allow override via env for tests
            let db_path_str = std::env::var("BUSFLOW_DB_PATH").unwrap_or(db_path_str);

            let pool = tokio::runtime::Handle::current()
                .block_on(create_pool(&db_path_str))
                .expect("failed to open SQLite database");

            tokio::runtime::Handle::current()
                .block_on(run_migrations(&pool))
                .expect("failed to run migrations");

            // --- Build the dependency graph (Clean Architecture wiring) ---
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

            // Manage services as Tauri state so commands can access them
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

            // Active business context (single-business v0.1). Set during setup.
            app.manage(AppState {
                business_id: RwLock::new(String::new()),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Business
            create_business,
            get_business,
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

fn main() {
    run();
}
