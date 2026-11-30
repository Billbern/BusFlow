use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct BusinessRow {
    pub id: String,
    pub name: String,
    pub legal_name: Option<String>,
    pub logo_path: Option<String>,
    pub address_line1: Option<String>,
    pub address_line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub currency: String,
    pub currency_exponent: i32,
    pub locale: String,
    pub timezone: String,
    pub tax_presets_json: String,
    pub payment_labels_json: String,
    pub invoice_prefix: String,
    pub receipt_prefix: String,
    pub quote_prefix: String,
    pub next_invoice_no: i32,
    pub next_receipt_no: i32,
    pub next_quote_no: i32,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CustomerRow {
    pub id: String,
    pub business_id: String,
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub address_line1: Option<String>,
    pub address_line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub notes: Option<String>,
    pub is_walkin: i32,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProductRow {
    pub id: String,
    pub business_id: String,
    pub name: String,
    pub sku: Option<String>,
    pub default_price_cents: i64,
    pub unit: String,
    pub track_stock: i32,
    pub stock_qty: f64,
    pub is_active: i32,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DocumentRow {
    pub id: String,
    pub business_id: String,
    pub r#type: String,
    pub doc_no: Option<String>,
    pub customer_id: Option<String>,
    pub parent_id: Option<String>,
    pub issue_date: String,
    pub due_date: Option<String>,
    pub expiry_date: Option<String>,
    pub currency: String,
    pub currency_exponent: i32,
    pub exchange_rate_to_base: Option<f64>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    pub status: String,
    pub notes: Option<String>,
    pub issued_at: Option<String>,
    pub voided_at: Option<String>,
    pub void_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct LineItemRow {
    pub id: String,
    pub document_id: String,
    pub product_id: Option<String>,
    pub position: i32,
    pub description: String,
    pub qty: f64,
    pub unit_price_cents: i64,
    pub line_disc_pct: f64,
    pub line_tax_rate: f64,
    pub line_tax_label: Option<String>,
    pub line_total_cents: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct PaymentRow {
    pub id: String,
    pub business_id: String,
    pub document_id: Option<String>,
    pub receipt_id: Option<String>,
    pub customer_id: Option<String>,
    pub amount_cents: i64,
    pub method: String,
    pub method_note: Option<String>,
    pub paid_at: String,
    pub reversed_by_id: Option<String>,
    pub reversed_at: Option<String>,
    pub reversed_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct StockMovementRow {
    pub id: String,
    pub business_id: String,
    pub product_id: String,
    pub movement_type: String,
    pub qty: f64,
    pub unit_cost_cents: Option<i64>,
    pub document_id: Option<String>,
    pub line_item_id: Option<String>,
    pub location_id: Option<String>,
    pub occurred_at: String,
    pub reversed_by_id: Option<String>,
    pub reversed_at: Option<String>,
    pub reversed_reason: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct AuditEventRow {
    pub id: String,
    pub business_id: String,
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

#[derive(Debug, Clone, FromRow)]
pub struct AppSettingRow {
    pub key: String,
    pub value: String,
}
