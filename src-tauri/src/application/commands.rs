use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Input: create a new draft document.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateDocumentCommand {
    pub customer_id: Option<String>,
    pub doc_type: String, // quotation | invoice | receipt
    pub issue_date: String,
    pub due_date: Option<String>,
    pub expiry_date: Option<String>,
    pub currency: String,
    pub notes: Option<String>,
    pub line_items: Vec<CreateLineItemCommand>,
}

/// Input: a line item to create on a draft document.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateLineItemCommand {
    pub product_id: Option<String>,
    pub description: String,
    pub qty: f64,
    pub unit_price_cents: i64,
    pub line_disc_pct: f64,
    pub line_tax_rate: f64,
    pub line_tax_label: Option<String>,
}

/// Input: issue a draft document (claims doc_no, transitions Draft->Sent).
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct IssueDocumentCommand {
    pub document_id: String,
}

/// Input: update a draft document's editable details.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct UpdateDocumentCommand {
    pub document_id: String,
    pub customer_id: Option<String>,
    pub due_date: Option<String>,
    pub expiry_date: Option<String>,
    pub notes: Option<String>,
}

/// Input: void an issued document.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct VoidDocumentCommand {
    pub document_id: String,
    pub reason: String,
}

/// Input: post a payment against an invoice.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct PostPaymentCommand {
    pub invoice_id: String,
    pub amount_cents: i64,
    pub method: String,
    pub method_note: Option<String>,
    pub paid_at: Option<String>,
    pub customer_id: Option<String>,
}

/// Input: create a customer.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateCustomerCommand {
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
    pub is_walkin: bool,
}

/// Input: update a customer.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct UpdateCustomerCommand {
    pub customer_id: String,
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
}

/// Input: create a product.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateProductCommand {
    pub name: String,
    pub sku: Option<String>,
    pub default_price_cents: i64,
    pub unit: String,
    pub track_stock: bool,
}

/// Input: update a product.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct UpdateProductCommand {
    pub product_id: String,
    pub name: String,
    pub sku: Option<String>,
    pub default_price_cents: i64,
    pub unit: String,
    pub track_stock: bool,
}

/// Input: reverse a payment.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct ReversePaymentCommand {
    pub payment_id: String,
    pub reason: String,
}

/// Input: reverse a stock movement.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct ReverseStockMovementCommand {
    pub movement_id: String,
    pub reason: String,
}

/// Input: record a stock movement (manual adjustment).
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct RecordStockMovementCommand {
    pub product_id: String,
    pub movement_type: String,
    pub qty: f64,
    pub document_id: Option<String>,
    pub line_item_id: Option<String>,
    pub occurred_at: Option<String>,
    pub note: Option<String>,
}

/// Input: universal search query.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct SearchCommand {
    pub q: String,
    pub limit: Option<i64>,
}

/// Input: backup.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateBackupCommand {
    pub passphrase: String,
    pub destination: String,
}

/// Input: restore.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct RestoreBackupCommand {
    pub archive_path: String,
    pub passphrase: String,
}

/// Input: business settings update.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct UpdateBusinessCommand {
    pub name: Option<String>,
    pub currency: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub invoice_prefix: Option<String>,
    pub receipt_prefix: Option<String>,
    pub quote_prefix: Option<String>,
}

/// Input: first-run setup — creates the initial business and walk-in customer.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct SetupBusinessCommand {
    pub name: String,
    pub legal_name: Option<String>,
    pub currency: String,
    pub locale: String,
    pub timezone: String,
    pub address_line1: Option<String>,
    pub address_line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub invoice_prefix: Option<String>,
    pub receipt_prefix: Option<String>,
    pub quote_prefix: Option<String>,
    pub seed_demo: bool,
}

/// Input: create a business (programmatic).
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CreateBusinessCommand {
    pub name: String,
    pub currency: String,
    pub locale: String,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct CommandResult<T> {
    pub ok: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> CommandResult<T> {
    pub fn ok(data: T) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
        }
    }
    pub fn err(message: String) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(message),
        }
    }
}
