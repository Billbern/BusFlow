use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Base DTO for a document as consumed by the UI.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct DocumentDto {
    pub id: String,
    pub doc_no: Option<String>,
    pub doc_type: String,
    pub status: String,
    pub customer_id: Option<String>,
    pub customer_name: Option<String>,
    pub parent_id: Option<String>,
    pub issue_date: String,
    pub due_date: Option<String>,
    pub expiry_date: Option<String>,
    pub currency: String,
    pub currency_exponent: i32,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    pub outstanding_cents: i64,
    pub notes: Option<String>,
    pub issued_at: Option<String>,
    pub voided_at: Option<String>,
    pub void_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct LineItemDto {
    pub id: String,
    pub document_id: String,
    pub product_id: Option<String>,
    pub product_name: Option<String>,
    pub position: i32,
    pub description: String,
    pub qty: f64,
    pub unit_price_cents: i64,
    pub line_disc_pct: f64,
    pub line_tax_rate: f64,
    pub line_tax_label: Option<String>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CustomerDto {
    pub id: String,
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub is_walkin: bool,
    pub balance_cents: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct ProductDto {
    pub id: String,
    pub name: String,
    pub sku: Option<String>,
    pub default_price_cents: i64,
    pub unit: String,
    pub track_stock: bool,
    pub stock_qty: f64,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct PaymentDto {
    pub id: String,
    pub document_id: Option<String>,
    pub receipt_id: Option<String>,
    pub customer_id: Option<String>,
    pub amount_cents: i64,
    pub method: String,
    pub method_note: Option<String>,
    pub paid_at: String,
    pub reversed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct StockMovementDto {
    pub id: String,
    pub product_id: String,
    pub product_name: Option<String>,
    pub movement_type: String,
    pub qty: f64,
    pub document_id: Option<String>,
    pub occurred_at: String,
    pub reversed_at: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct AuditEventDto {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub actor: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    pub note: Option<String>,
    pub occurred_at: String,
    pub device_origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct DocumentTraceDto {
    pub document: DocumentDto,
    pub ancestors: Vec<DocumentDto>,
    pub descendants: Vec<DocumentDto>,
    pub line_items: Vec<LineItemDto>,
    pub stock_movements: Vec<StockMovementDto>,
    pub payments: Vec<PaymentDto>,
    pub audit_events: Vec<AuditEventDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct SearchResultDto {
    pub kind: String, // document | customer | product | payment
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub amount_cents: Option<i64>,
    pub doc_no: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct TimelineEventDto {
    pub kind: String, // document | payment
    pub entity_id: String,
    pub label: String,
    pub sub_label: Option<String>,
    pub amount_cents: Option<i64>,
    pub occurred_at: String,
    pub doc_no: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct ProductTraceEventDto {
    pub kind: String, // movement | sale
    pub entity_id: String,
    pub action: String,
    pub qty: f64,
    pub occurred_at: String,
    pub linked_doc: Option<String>,
    pub document_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct BusinessDto {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub currency_exponent: i32,
    pub locale: String,
    pub timezone: String,
    pub invoice_prefix: String,
    pub receipt_prefix: String,
    pub quote_prefix: String,
    pub next_invoice_no: i32,
    pub next_receipt_no: i32,
    pub next_quote_no: i32,
}
