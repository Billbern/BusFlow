use crate::domain::entities::{
    Customer, Document, LineItem, Payment, Product, StockMovement,
};
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{
    DocumentStatus, DocumentType, MovementType, PaymentMethod, PrefixedId, UtcTimestamp,
};
use crate::infrastructure::db::sqlite::models::*;

pub fn parse_prefixed_id(s: &str) -> Result<PrefixedId, DomainError> {
    PrefixedId::parse(s)
}

pub fn parse_utc(s: &str) -> Result<UtcTimestamp, DomainError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| UtcTimestamp(dt.with_timezone(&chrono::Utc)))
        .map_err(|_| DomainError::Validation(format!("Invalid timestamp: {s}")))
}

fn parse_opt_utc(s: &Option<String>) -> Result<Option<UtcTimestamp>, DomainError> {
    match s {
        Some(v) => Ok(Some(parse_utc(v)?)),
        None => Ok(None),
    }
}

impl TryFrom<BusinessRow> for () {
    type Error = DomainError;
    fn try_from(_: BusinessRow) -> Result<Self, Self::Error> {
        Ok(())
    }
}

impl TryFrom<DocumentRow> for Document {
    type Error = DomainError;

    fn try_from(row: DocumentRow) -> Result<Self, Self::Error> {
        let status = DocumentStatus::from_str(&row.status)?;
        let doc_type = DocumentType::from_str(&row.r#type)?;
        Ok(Document {
            id: parse_prefixed_id(&row.id)?,
            business_id: parse_prefixed_id(&row.business_id)?,
            customer_id: row.customer_id.as_deref().map(parse_prefixed_id).transpose()?,
            doc_type,
            doc_no: row.doc_no,
            status,
            issue_date: parse_utc(&row.issue_date)?,
            due_date: parse_opt_utc(&row.due_date)?,
            expiry_date: parse_opt_utc(&row.expiry_date)?,
            currency: row.currency,
            currency_exponent: row.currency_exponent,
            exchange_rate_to_base: row.exchange_rate_to_base,
            subtotal_cents: row.subtotal_cents,
            discount_cents: row.discount_cents,
            tax_cents: row.tax_cents,
            total_cents: row.total_cents,
            amount_paid_cents: row.amount_paid_cents,
            lines: Vec::new(), // hydrated separately
            notes: row.notes,
            issued_at: parse_opt_utc(&row.issued_at)?,
            voided_at: parse_opt_utc(&row.voided_at)?,
            void_reason: row.void_reason,
            created_at: parse_utc(&row.created_at)?,
            updated_at: parse_utc(&row.updated_at)?,
            deleted_at: parse_opt_utc(&row.deleted_at)?,
            parent_id: row.parent_id.as_deref().map(parse_prefixed_id).transpose()?,
            uncommitted_events: Vec::new(),
        })
    }
}

impl TryFrom<LineItemRow> for LineItem {
    type Error = DomainError;

    fn try_from(row: LineItemRow) -> Result<Self, Self::Error> {
        Ok(LineItem {
            id: parse_prefixed_id(&row.id)?,
            document_id: parse_prefixed_id(&row.document_id)?,
            product_id: row.product_id.as_deref().map(parse_prefixed_id).transpose()?,
            position: row.position,
            description: row.description,
            qty: row.qty,
            unit_price_cents: row.unit_price_cents,
            line_disc_pct: row.line_disc_pct,
            line_tax_rate: row.line_tax_rate,
            line_tax_label: row.line_tax_label,
        })
    }
}

impl TryFrom<CustomerRow> for Customer {
    type Error = DomainError;

    fn try_from(row: CustomerRow) -> Result<Self, Self::Error> {
        Ok(Customer {
            id: parse_prefixed_id(&row.id)?,
            business_id: parse_prefixed_id(&row.business_id)?,
            name: row.name,
            phone: row.phone,
            whatsapp: row.whatsapp,
            email: row.email,
            address_line1: row.address_line1,
            address_line2: row.address_line2,
            city: row.city,
            state: row.state,
            postal_code: row.postal_code,
            country: row.country,
            notes: row.notes,
            is_walkin: row.is_walkin != 0,
            created_at: parse_utc(&row.created_at)?,
            updated_at: parse_utc(&row.updated_at)?,
            deleted_at: parse_opt_utc(&row.deleted_at)?,
        })
    }
}

impl TryFrom<ProductRow> for Product {
    type Error = DomainError;

    fn try_from(row: ProductRow) -> Result<Self, Self::Error> {
        Ok(Product {
            id: parse_prefixed_id(&row.id)?,
            business_id: parse_prefixed_id(&row.business_id)?,
            name: row.name,
            sku: row.sku,
            default_price_cents: row.default_price_cents,
            unit: row.unit,
            track_stock: row.track_stock != 0,
            stock_qty: row.stock_qty,
            is_active: row.is_active != 0,
            created_at: parse_utc(&row.created_at)?,
            updated_at: parse_utc(&row.updated_at)?,
            deleted_at: parse_opt_utc(&row.deleted_at)?,
        })
    }
}

impl TryFrom<PaymentRow> for Payment {
    type Error = DomainError;

    fn try_from(row: PaymentRow) -> Result<Self, Self::Error> {
        let method = PaymentMethod::from_str(&row.method)?;
        Ok(Payment {
            id: parse_prefixed_id(&row.id)?,
            business_id: parse_prefixed_id(&row.business_id)?,
            document_id: row.document_id.as_deref().map(parse_prefixed_id).transpose()?,
            receipt_id: row.receipt_id.as_deref().map(parse_prefixed_id).transpose()?,
            customer_id: row.customer_id.as_deref().map(parse_prefixed_id).transpose()?,
            amount_cents: row.amount_cents,
            method,
            method_note: row.method_note,
            paid_at: parse_utc(&row.paid_at)?,
            reversed_by_id: row.reversed_by_id.as_deref().map(parse_prefixed_id).transpose()?,
            reversed_at: parse_opt_utc(&row.reversed_at)?,
            reversed_reason: row.reversed_reason,
            created_at: parse_utc(&row.created_at)?,
        })
    }
}

impl TryFrom<StockMovementRow> for StockMovement {
    type Error = DomainError;

    fn try_from(row: StockMovementRow) -> Result<Self, Self::Error> {
        let movement_type = MovementType::from_str(&row.movement_type)?;
        Ok(StockMovement {
            id: parse_prefixed_id(&row.id)?,
            business_id: parse_prefixed_id(&row.business_id)?,
            product_id: parse_prefixed_id(&row.product_id)?,
            movement_type,
            qty: row.qty,
            unit_cost_cents: row.unit_cost_cents,
            document_id: row.document_id.as_deref().map(parse_prefixed_id).transpose()?,
            line_item_id: row.line_item_id.as_deref().map(parse_prefixed_id).transpose()?,
            occurred_at: parse_utc(&row.occurred_at)?,
            reversed_by_id: row.reversed_by_id.as_deref().map(parse_prefixed_id).transpose()?,
            reversed_at: parse_opt_utc(&row.reversed_at)?,
            reversed_reason: row.reversed_reason,
            note: row.note,
            created_at: parse_utc(&row.created_at)?,
        })
    }
}
