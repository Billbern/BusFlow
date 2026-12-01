pub mod app_state;
pub mod business_cmd;
pub mod customer_cmd;
pub mod document_cmd;
pub mod payment_cmd;
pub mod product_cmd;
pub mod search_cmd;
pub mod settings_cmd;
pub mod stock_cmd;
pub mod trace_cmd;
pub mod backup_cmd;
pub mod pdf_cmd;

pub use app_state::AppState;

// Re-export all Tauri command handlers so `main.rs` can glob-import them.
pub use business_cmd::{
    create_business, get_business, setup_business, update_business,
};
pub use customer_cmd::{
    create_customer, customer_balance, delete_customer, get_customer_walkin, list_customers,
    update_customer,
};
pub use document_cmd::{
    add_line_item, create_document, get_document, issue_document, list_documents,
    list_outstanding_invoices, update_document, void_document,
};
pub use payment_cmd::{list_payments_for_document, post_payment, reverse_payment};
pub use product_cmd::{
    create_product, delete_product, list_products, recompute_product_stock, update_product,
};
pub use search_cmd::search;
pub use settings_cmd::{get_settings, set_setting};
pub use stock_cmd::{
    list_stock_for_product, product_trace, record_stock_movement, reverse_stock_movement,
};
pub use trace_cmd::{customer_timeline, trace_document};
pub use backup_cmd::{create_backup, restore_backup};
pub use pdf_cmd::render_document_pdf;
