use crate::domain::entities::line_item::{LineItem, MoneySnapshot};
use crate::domain::errors::DomainError;
use crate::domain::events::DocumentEvent;
use crate::domain::value_objects::{
    DocumentStatus, DocumentType, Money, PrefixedId, UtcTimestamp,
};

/// Document is the aggregate root. It owns its line items and enforces the
/// traceability invariants: immutability after issue, legal state transitions,
/// and overpayment protection.
///
/// All fields are pub for repository access; mutation happens only through
/// methods that enforce business rules.
#[derive(Debug, Clone)]
pub struct Document {
    pub id: PrefixedId,
    pub business_id: PrefixedId,
    pub customer_id: Option<PrefixedId>,
    pub doc_type: DocumentType,
    pub doc_no: Option<String>,
    pub status: DocumentStatus,
    pub issue_date: UtcTimestamp,
    pub due_date: Option<UtcTimestamp>,
    pub expiry_date: Option<UtcTimestamp>,
    pub currency: String,
    pub currency_exponent: i32,
    pub exchange_rate_to_base: Option<f64>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64, // cache, recomputed in same tx as payments
    pub lines: Vec<LineItem>,
    pub notes: Option<String>,
    pub issued_at: Option<UtcTimestamp>,
    pub voided_at: Option<UtcTimestamp>,
    pub void_reason: Option<String>,
    pub created_at: UtcTimestamp,
    pub updated_at: UtcTimestamp,
    pub deleted_at: Option<UtcTimestamp>,
    pub parent_id: Option<PrefixedId>,

    // Domain events raised during mutation, flushed to audit log on commit.
    pub uncommitted_events: Vec<DocumentEvent>,
}

impl Document {
    /// Factory: create a new Draft document.
    pub fn new_draft(
        business_id: PrefixedId,
        customer_id: Option<PrefixedId>,
        doc_type: DocumentType,
        issue_date: UtcTimestamp,
        currency: String,
    ) -> Self {
        Self {
            id: PrefixedId::new_document(),
            business_id,
            customer_id,
            doc_type,
            doc_no: None,
            status: DocumentStatus::Draft,
            issue_date,
            due_date: None,
            expiry_date: None,
            currency,
            currency_exponent: 2,
            exchange_rate_to_base: None,
            subtotal_cents: 0,
            discount_cents: 0,
            tax_cents: 0,
            total_cents: 0,
            amount_paid_cents: 0,
            lines: Vec::new(),
            notes: None,
            issued_at: None,
            voided_at: None,
            void_reason: None,
            created_at: UtcTimestamp::now(),
            updated_at: UtcTimestamp::now(),
            deleted_at: None,
            parent_id: None,
            uncommitted_events: Vec::new(),
        }
    }

    /// Guard: only draft documents can be edited (TRC-R2 immutability).
    fn ensure_draft(&self) -> Result<(), DomainError> {
        if self.status != DocumentStatus::Draft {
            return Err(DomainError::DocumentIsImmutable(self.status.as_str().to_string()));
        }
        Ok(())
    }

    /// Add a line item to a draft document.
    pub fn add_line_item(&mut self, item: LineItem) -> Result<PrefixedId, DomainError> {
        self.ensure_draft()?;
        let id = item.id.clone();
        self.lines.push(item);
        self.recalculate_totals();
        self.updated_at = UtcTimestamp::now();
        self.uncommitted_events.push(DocumentEvent::LineItemAdded {
            document_id: self.id.clone(),
            line_item_id: id,
        });
        Ok(id)
    }

    /// Remove a line item by ID from a draft document.
    pub fn remove_line_item(&mut self, line_item_id: &PrefixedId) -> Result<(), DomainError> {
        self.ensure_draft()?;
        let before_len = self.lines.len();
        self.lines.retain(|l| &l.id != line_item_id);
        if self.lines.len() == before_len {
            return Err(DomainError::NotFound {
                entity: "line_item".into(),
                id: line_item_id.as_str().to_string(),
            });
        }
        self.recalculate_totals();
        self.updated_at = UtcTimestamp::now();
        self.uncommitted_events.push(DocumentEvent::LineItemRemoved {
            document_id: self.id.clone(),
            line_item_id: line_item_id.clone(),
        });
        Ok(())
    }

    /// Update editable fields of a draft document.
    pub fn update_details(
        &mut self,
        customer_id: Option<PrefixedId>,
        due_date: Option<UtcTimestamp>,
        expiry_date: Option<UtcTimestamp>,
        notes: Option<String>,
    ) -> Result<(), DomainError> {
        self.ensure_draft()?;
        self.customer_id = customer_id;
        self.due_date = due_date;
        self.expiry_date = expiry_date;
        self.notes = notes;
        self.updated_at = UtcTimestamp::now();
        Ok(())
    }

    /// Issue the document (Draft -> Sent). doc_no is claimed externally by the repo.
    pub fn issue(&mut self, doc_no: String) -> Result<(), DomainError> {
        self.ensure_draft()?;
        self.status.validate_transition(DocumentStatus::Sent)?;

        self.doc_no = Some(doc_no);
        self.status = DocumentStatus::Sent;
        self.issued_at = Some(UtcTimestamp::now());
        self.updated_at = UtcTimestamp::now();

        self.uncommitted_events.push(DocumentEvent::Issued {
            document_id: self.id.clone(),
            doc_no: self.doc_no.clone().unwrap(),
        });

        Ok(())
    }

    /// Link this document as a child of a parent (quote -> invoice conversion).
    pub fn set_parent(&mut self, parent_id: PrefixedId) {
        self.parent_id = Some(parent_id);
        self.updated_at = UtcTimestamp::now();
    }

    /// Apply a payment to an invoice/receipt (TRC-R1: Sent->Partial->Paid).
    pub fn apply_payment(&mut self, amount_cents: i64) -> Result<(), DomainError> {
        if !self.status.accepts_payment() {
            return Err(DomainError::Validation(
                "Can only apply payments to sent or partially-paid documents".into(),
            ));
        }

        let new_total_paid = self.amount_paid_cents + amount_cents;
        if new_total_paid > self.total_cents {
            return Err(DomainError::Overpayment {
                total: self.total_cents,
                paid: self.amount_paid_cents,
                attempted: amount_cents,
            });
        }

        let new_status = if new_total_paid == self.total_cents {
            DocumentStatus::Paid
        } else {
            DocumentStatus::Partial
        };
        self.status.validate_transition(new_status)?;

        self.amount_paid_cents = new_total_paid;
        self.status = new_status;
        self.updated_at = UtcTimestamp::now();

        self.uncommitted_events.push(DocumentEvent::PaymentApplied {
            document_id: self.id.clone(),
            amount_cents,
        });

        Ok(())
    }

    /// Void an issued document (TRC-R2: void with reason).
    pub fn void(&mut self, reason: String) -> Result<(), DomainError> {
        self.status.validate_transition(DocumentStatus::Void)?;
        self.status = DocumentStatus::Void;
        self.voided_at = Some(UtcTimestamp::now());
        self.void_reason = Some(reason.clone());
        self.updated_at = UtcTimestamp::now();
        self.uncommitted_events.push(DocumentEvent::Voided {
            document_id: self.id.clone(),
            reason,
        });
        Ok(())
    }

    fn recalculate_totals(&mut self) {
        let snapshot = MoneySnapshot::from_items(&self.lines);
        self.subtotal_cents = snapshot.subtotal_cents;
        self.discount_cents = snapshot.discount_cents;
        self.tax_cents = snapshot.tax_cents;
        self.total_cents = snapshot.total_cents;
    }

    // ---- derived helpers ----

    pub fn outstanding_cents(&self) -> i64 {
        self.total_cents.saturating_sub(self.amount_paid_cents)
    }

    pub fn is_paid(&self) -> bool {
        self.status == DocumentStatus::Paid
    }

    pub fn is_void(&self) -> bool {
        self.status == DocumentStatus::Void
    }

    pub fn is_draft(&self) -> bool {
        self.status == DocumentStatus::Draft
    }
}
