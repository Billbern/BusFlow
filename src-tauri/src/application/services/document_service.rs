use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::application::ports::UnitOfWork;
use crate::domain::entities::line_item::LineItem;
use crate::domain::errors::DomainError;
use crate::domain::events::DocumentEvent;
use crate::domain::value_objects::{
    DocumentStatus, DocumentType, PrefixedId, UtcTimestamp,
};
use chrono::{DateTime, Utc};

pub struct DocumentService {
    uow: Arc<dyn UnitOfWork>,
}

impl DocumentService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn create_draft(
        &self,
        business_id: &str,
        cmd: CreateDocumentCommand,
    ) -> Result<DocumentDto, DomainError> {
        let bid = PrefixedId::parse(business_id)?;
        let doc_type: DocumentType = cmd.doc_type.parse().map_err(|e: DomainError| e)?;
        let issue_date = parse_utc(&cmd.issue_date)?;
        let mut tx = self.uow.begin().await?;

        let mut doc = crate::domain::entities::Document::new_draft(
            bid,
            cmd.customer_id.as_ref().and_then(|c| PrefixedId::parse(c).ok()),
            doc_type,
            issue_date,
            cmd.currency,
        );
        doc.due_date = cmd.due_date.as_ref().map(|d| parse_utc(d)).transpose()?;
        doc.expiry_date = cmd.expiry_date.as_ref().map(|d| parse_utc(d)).transpose()?;
        doc.notes = cmd.notes;

        for (pos, li) in cmd.line_items.into_iter().enumerate() {
            doc.add_line_item(LineItem::new(
                doc.id.clone(),
                pos as i32,
                li.description,
                li.qty,
                li.unit_price_cents,
                li.line_disc_pct,
                li.line_tax_rate,
                li.line_tax_label,
            )?)?;
        }

        tx.documents().save(&mut doc).await?;
        tx.flush_document_events(&doc).await?;
        tx.commit().await?;
        Ok(document_to_dto(&doc, None, None, None, None))
    }

    pub async fn add_line_item(
        &self,
        _business_id: &str,
        document_id: &str,
        li: CreateLineItemCommand,
    ) -> Result<LineItemDto, DomainError> {
        let mut tx = self.uow.begin().await?;
        let mut doc = tx
            .documents()
            .find_by_id(document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: document_id.to_string(),
            })?;
        let id = doc.add_line_item(LineItem::new(
            doc.id.clone(),
            doc.lines.len() as i32,
            li.description,
            li.qty,
            li.unit_price_cents,
            li.line_disc_pct,
            li.line_tax_rate,
            li.line_tax_label,
        )?)?;
        tx.documents().save(&mut doc).await?;
        tx.flush_document_events(&doc).await?;
        tx.commit().await?;
        let created = doc.lines.iter().find(|l| l.id == id).unwrap();
        Ok(line_item_to_dto(created, None, None))
    }

    pub async fn update_draft(
        &self,
        _business_id: &str,
        cmd: UpdateDocumentCommand,
    ) -> Result<DocumentDto, DomainError> {
        let mut tx = self.uow.begin().await?;
        let mut doc = tx
            .documents()
            .find_by_id(&cmd.document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: cmd.document_id.clone(),
            })?;
        doc.update_details(
            cmd.customer_id.as_ref().and_then(|c| PrefixedId::parse(c).ok()),
            cmd.due_date.as_ref().map(|d| parse_utc(d)).transpose()?,
            cmd.expiry_date.as_ref().map(|d| parse_utc(d)).transpose()?,
            cmd.notes,
        )?;
        tx.documents().save(&mut doc).await?;
        tx.flush_document_events(&doc).await?;
        tx.commit().await?;
        Ok(document_to_dto(&doc, None, None, None, None))
    }

    pub async fn void_document(
        &self,
        business_id: &str,
        cmd: VoidDocumentCommand,
    ) -> Result<DocumentDto, DomainError> {
        let mut tx = self.uow.begin().await?;
        let mut doc = tx
            .documents()
            .find_by_id(&cmd.document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: cmd.document_id.clone(),
            })?;
        doc.void(cmd.reason.clone())?;
        tx.documents().save(&mut doc).await?;
        tx.flush_document_events(&doc).await?;
        tx.commit().await?;
        Ok(document_to_dto(&doc, None, None, None, None))
    }

    pub async fn get(
        &self,
        _business_id: &str,
        document_id: &str,
    ) -> Result<DocumentDto, DomainError> {
        let mut tx = self.uow.begin().await?;
        let doc = tx
            .documents()
            .find_by_id(document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: document_id.to_string(),
            })?;
        tx.commit().await?;
        Ok(document_to_dto(&doc, None, None, None, None))
    }

    /// Fetch the domain Document entity with line items hydrated (for PDF rendering).
    pub async fn get_document_entity(
        &self,
        document_id: &str,
    ) -> Result<crate::domain::entities::Document, DomainError> {
        let mut tx = self.uow.begin().await?;
        let mut doc = tx
            .documents()
            .find_by_id(document_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: document_id.to_string(),
            })?;
        let lines = tx.documents().find_line_items(document_id).await?;
        doc.lines = lines;
        tx.commit().await?;
        Ok(doc)
    }

    pub async fn list(
        &self,
        business_id: &str,
        doc_type: Option<DocumentType>,
    ) -> Result<Vec<DocumentDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let docs = tx.documents().list_for_business(business_id, doc_type, 1000, 0).await?;
        tx.commit().await?;
        Ok(docs.into_iter().map(|d| document_to_dto(&d, None, None, None, None)).collect())
    }

    pub async fn list_outstanding_invoices(
        &self,
        business_id: &str,
    ) -> Result<Vec<DocumentDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let docs = tx.documents().list_outstanding_invoices(business_id).await?;
        tx.commit().await?;
        Ok(docs.into_iter().map(|d| document_to_dto(&d, None, None, None, None)).collect())
    }
}

fn parse_utc(s: &str) -> Result<UtcTimestamp, DomainError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| UtcTimestamp(dt.with_timezone(&Utc)))
        .map_err(|_| DomainError::Validation(format!("Invalid timestamp: {s}")))
}

pub fn document_to_dto(
    doc: &crate::domain::entities::Document,
    _customer_name: Option<String>,
    _line_items: Option<Vec<crate::domain::entities::line_item::LineItem>>,
    _stock: Option<Vec<crate::domain::entities::stock_movement::StockMovement>>,
    _audit: Option<Vec<crate::infrastructure::db::sqlite::models::AuditEventRow>>,
) -> DocumentDto {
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

fn line_item_to_dto(
    li: &crate::domain::entities::line_item::LineItem,
    _product_name: Option<String>,
    _snapshot: Option<crate::domain::entities::line_item::MoneySnapshot>,
) -> LineItemDto {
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
