use std::sync::Arc;

use crate::application::dtos::*;
use crate::application::ports::UnitOfWork;
use crate::domain::errors::DomainError;

pub struct TraceService {
    uow: Arc<dyn UnitOfWork>,
}

impl TraceService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn trace_document(
        &self,
        business_id: &str,
        document_id: &str,
    ) -> Result<DocumentTraceDto, DomainError> {
        let mut tx = self.uow.begin().await?;

        let doc = tx
            .documents()
            .find_by_id(document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: document_id.to_string(),
            })?;

        // Chain: ancestors + descendants
        let ancestors = tx
            .documents()
            .find_ancestors(business_id, document_id)
            .await?;
        let descendants = tx
            .documents()
            .find_descendants(business_id, document_id)
            .await?;

        // Goods: line items + stock movements + payments
        let line_items = tx
            .documents()
            .find_line_items(document_id)
            .await?;
        let stock_movements = tx
            .stock_movements()
            .list_for_document(document_id)
            .await?;
        let payments = tx.payments().list_for_document(document_id).await?;

        // Audit
        let audit_rows = tx
            .audit_logs()
            .list_for_entity(document_id, 100, 0)
            .await?;

        tx.commit().await?;

        Ok(DocumentTraceDto {
            document: document_to_dto_trace(&doc),
            ancestors: ancestors
                .into_iter()
                .map(|doc| document_to_dto_trace(&doc))
                .collect(),
            descendants: descendants
                .into_iter()
                .map(|doc| document_to_dto_trace(&doc))
                .collect(),
            line_items: line_items
                .into_iter()
                .map(|li| line_item_to_dto_trace(&li))
                .collect(),
            stock_movements: stock_movements
                .into_iter()
                .map(|sm| stock_movement_to_dto(&sm))
                .collect(),
            payments: payments
                .into_iter()
                .map(|p| payment_to_dto(&p))
                .collect(),
            audit_events: audit_rows
                .into_iter()
                .map(|row| audit_row_to_dto(&row))
                .collect(),
        })
    }

    pub async fn customer_timeline(
        &self,
        business_id: &str,
        customer_id: &str,
    ) -> Result<Vec<crate::application::dtos::TimelineEventDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let events = tx
            .documents()
            .customer_timeline(business_id, customer_id)
            .await?;
        tx.commit().await?;
        Ok(events)
    }

    pub async fn product_trace(
        &self,
        business_id: &str,
        product_id: &str,
    ) -> Result<Vec<crate::application::dtos::ProductTraceEventDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let events = tx
            .stock_movements()
            .product_trace(business_id, product_id)
            .await?;
        tx.commit().await?;
        Ok(events)
    }
}

fn document_to_dto_trace(doc: &crate::domain::entities::Document) -> DocumentDto {
    DocumentDto {
        id: doc.id.as_str().to_string(),
        doc_no: doc.doc_no.clone(),
        doc_type: doc.doc_type.as_str().to_string(),
        status: doc.status.as_str().to_string(),
        customer_id: doc.customer_id.as_ref().map(|c| c.as_str().to_string()),
        customer_name: None,
        parent_id: doc.parent_id.as_ref().map(|p| p.as_str().to_string()),
        issue_date: doc.issue_date.to_iso8601(),
        due_date: doc.due_date.as_ref().map(|d| d.to_iso8601()),
        expiry_date: doc.expiry_date.as_ref().map(|d| d.to_iso8601()),
        currency: doc.currency.clone(),
        currency_exponent: doc.currency_exponent,
        subtotal_cents: doc.subtotal_cents,
        discount_cents: doc.discount_cents,
        tax_cents: doc.tax_cents,
        total_cents: doc.total_cents,
        amount_paid_cents: doc.amount_paid_cents,
        outstanding_cents: doc.outstanding_cents(),
        notes: doc.notes.clone(),
        issued_at: doc.issued_at.as_ref().map(|d| d.to_iso8601()),
        voided_at: doc.voided_at.as_ref().map(|d| d.to_iso8601()),
        void_reason: doc.void_reason.clone(),
        created_at: doc.created_at.to_iso8601(),
        updated_at: doc.updated_at.to_iso8601(),
        deleted_at: doc.deleted_at.as_ref().map(|d| d.to_iso8601()),
    }
}

fn line_item_to_dto_trace(li: &crate::domain::entities::line_item::LineItem) -> LineItemDto {
    LineItemDto {
        id: li.id.as_str().to_string(),
        document_id: li.document_id.as_str().to_string(),
        product_id: li.product_id.as_ref().map(|p| p.as_str().to_string()),
        product_name: None,
        position: li.position,
        description: li.description.clone(),
        qty: li.qty,
        unit_price_cents: li.unit_price_cents,
        line_disc_pct: li.line_disc_pct,
        line_tax_rate: li.line_tax_rate,
        line_tax_label: li.line_tax_label.clone(),
        subtotal_cents: li.subtotal_cents(),
        discount_cents: li.discount_cents(),
        tax_cents: li.tax_cents(),
        total_cents: li.total_cents(),
    }
}

fn stock_movement_to_dto(
    sm: &crate::domain::entities::stock_movement::StockMovement,
) -> StockMovementDto {
    StockMovementDto {
        id: sm.id.as_str().to_string(),
        product_id: sm.product_id.as_str().to_string(),
        product_name: None,
        movement_type: sm.movement_type.as_str().to_string(),
        qty: sm.qty,
        document_id: sm.document_id.as_ref().map(|d| d.as_str().to_string()),
        occurred_at: sm.occurred_at.to_iso8601(),
        reversed_at: sm.reversed_at.as_ref().map(|d| d.to_iso8601()),
        note: sm.note.clone(),
    }
}

fn payment_to_dto(p: &crate::domain::entities::Payment) -> PaymentDto {
    PaymentDto {
        id: p.id.as_str().to_string(),
        document_id: p.document_id.as_ref().map(|d| d.as_str().to_string()),
        receipt_id: p.receipt_id.as_ref().map(|d| d.as_str().to_string()),
        customer_id: p.customer_id.as_ref().map(|d| d.as_str().to_string()),
        amount_cents: p.amount_cents,
        method: p.method.as_str().to_string(),
        method_note: p.method_note.clone(),
        paid_at: p.paid_at.to_iso8601(),
        reversed_at: p.reversed_at.as_ref().map(|d| d.to_iso8601()),
        created_at: p.created_at.to_iso8601(),
    }
}

fn audit_row_to_dto(
    row: &crate::infrastructure::db::sqlite::models::AuditEventRow,
) -> AuditEventDto {
    AuditEventDto {
        id: row.id.clone(),
        entity_type: row.entity_type.clone(),
        entity_id: row.entity_id.clone(),
        action: row.action.clone(),
        actor: row.actor.clone(),
        before_json: row.before_json.clone(),
        after_json: row.after_json.clone(),
        note: row.note.clone(),
        occurred_at: row.occurred_at.clone(),
        device_origin: row.device_origin.clone(),
    }
}
