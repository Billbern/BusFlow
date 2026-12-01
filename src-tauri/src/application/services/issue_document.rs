use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::application::ports::UnitOfWork;
use crate::domain::entities::line_item::LineItem;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{
    DocumentStatus, DocumentType, PaymentMethod, PrefixedId, UtcTimestamp,
};
use chrono::Utc;
use serde_json;

/// IssueDocumentService: claims a doc number, transitions Draft->Sent, persists,
/// and flushes domain events to the audit log — all in one transaction.
pub struct IssueDocumentService {
    uow: Arc<dyn UnitOfWork>,
}

impl IssueDocumentService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn execute(
        &self,
        cmd: IssueDocumentCommand,
    ) -> Result<DocumentDto, DomainError> {
        let document_id = PrefixedId::parse(&cmd.document_id)?;
        let mut tx = self.uow.begin().await?;

        let mut doc = tx
            .documents()
            .find_by_id(document_id.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: cmd.document_id.clone(),
            })?;

        if doc.status != DocumentStatus::Draft {
            return Err(DomainError::DocumentIsImmutable(doc.status.as_str().to_string()));
        }

        let doc_no = tx
            .documents()
            .claim_next_number(&doc.business_id.as_str(), doc.doc_type.as_str())
            .await?;

        doc.issue(doc_no.clone())?;
        tx.documents().save(&mut doc).await?;
        tx.flush_document_events(&doc).await?;
        tx.commit().await?;

        Ok(crate::application::services::document_service::document_to_dto(
            &doc, None, None, None, None,
        ))
    }
}

/// PostPaymentService: applies a payment to an invoice, creates the payment
/// ledger entry, auto-creates a receipt document, and updates stock — all
/// atomically with audit events (PRD-F5.2, F4.5).
pub struct PostPaymentService {
    uow: Arc<dyn UnitOfWork>,
}

impl PostPaymentService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn execute(&self, cmd: PostPaymentCommand) -> Result<(), DomainError> {
        let invoice_id = PrefixedId::parse(&cmd.invoice_id)?;
        let amount_cents = cmd.amount_cents;
        let method: PaymentMethod = PaymentMethod::from_str(&cmd.method)
            .map_err(|e: DomainError| e)?;
        let paid_at = UtcTimestamp::now();

        let mut tx = self.uow.begin().await?;

        // 1. Fetch invoice aggregate
        let mut invoice = tx
            .documents()
            .find_by_id(invoice_id.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "document".into(),
                id: cmd.invoice_id.clone(),
            })?;

        if invoice.doc_type != DocumentType::Invoice {
            return Err(DomainError::Validation(
                "Payments can only be posted against invoices".into(),
            ));
        }

        // 2. Apply payment in domain (validates overpayment, updates status)
        invoice.apply_payment(amount_cents)?;

        // 3. Persist updated invoice
        tx.documents().save(&mut invoice).await?;

        // 4. Create payment ledger entry
        let customer_id = cmd
            .customer_id
            .as_ref()
            .and_then(|c| PrefixedId::parse(c).ok());
        let mut payment = crate::domain::entities::Payment::new(
            invoice.business_id.clone(),
            Some(invoice.id.clone()),
            customer_id.clone(),
            amount_cents,
            method,
            cmd.method_note.clone(),
            paid_at,
        )?;
        tx.payments().save(&mut payment).await?;

        // 5. Auto-create receipt document (PRD-F4.5)
        let mut receipt = crate::domain::entities::Document::new_draft(
            invoice.business_id.clone(),
            invoice.customer_id.clone(),
            DocumentType::Receipt,
            UtcTimestamp::now(),
            invoice.currency.clone(),
        );
        receipt.set_parent(invoice.id.clone());
        receipt.add_line_item(
            LineItem::new(
                receipt.id.clone(),
                1,
                format!(
                    "Payment against {}",
                    invoice.doc_no.clone().unwrap_or_default()
                ),
                1.0,
                amount_cents,
                0.0,
                0.0,
                None,
            )?,
        )?;
        let receipt_no = tx
            .documents()
            .claim_next_number(&invoice.business_id.as_str(), "receipt")
            .await?;
        receipt.issue(receipt_no.clone())?;
        tx.documents().save(&mut receipt).await?;

        // 6. Reliable signals: flush audit events for both documents + payment
        tx.flush_document_events(&invoice).await?;
        tx.flush_document_events(&receipt).await?;
        let after_json = serde_json::to_string(&payment).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: invoice.business_id.as_str().to_string(),
                entity_type: "payment".into(),
                entity_id: payment.id.as_str().to_string(),
                action: "pay".into(),
                actor: "owner".into(),
                before_json: None,
                after_json,
                note: cmd.method_note.clone(),
                device_origin: "desktop".into(),
            })
            .await?;

        // 7. Commit — if anything above failed, everything rolls back
        tx.commit().await?;

        Ok(())
    }
}
