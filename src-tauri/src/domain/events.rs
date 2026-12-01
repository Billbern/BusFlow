use crate::domain::value_objects::{Money, PrefixedId, UtcTimestamp};

/// Domain events are the "signals" raised by domain entities during mutation.
/// The application layer collects them and persists them to the audit log inside
/// the same transaction as the state change (Unit of Work pattern).
#[derive(Debug, Clone, serde::Serialize)]
pub enum DocumentEvent {
    Issued {
        document_id: PrefixedId,
        doc_no: String,
    },
    PaymentApplied {
        document_id: PrefixedId,
        amount_cents: i64,
    },
    Voided {
        document_id: PrefixedId,
        reason: String,
    },
    Converted {
        document_id: PrefixedId,
        parent_id: PrefixedId,
    },
    LineItemAdded {
        document_id: PrefixedId,
        line_item_id: PrefixedId,
    },
    LineItemRemoved {
        document_id: PrefixedId,
        line_item_id: PrefixedId,
    },
}

impl DocumentEvent {
    pub fn action(&self) -> &'static str {
        match self {
            Self::Issued { .. } => "issue",
            Self::PaymentApplied { .. } => "pay",
            Self::Voided { .. } => "void",
            Self::Converted { .. } => "convert",
            Self::LineItemAdded { .. } => "create",
            Self::LineItemRemoved { .. } => "update",
        }
    }

    pub fn entity_id(&self) -> PrefixedId {
        match self {
            Self::Issued { document_id, .. }
            | Self::PaymentApplied { document_id, .. }
            | Self::Voided { document_id, .. }
            | Self::Converted { document_id, .. }
            | Self::LineItemAdded { document_id, .. }
            | Self::LineItemRemoved { document_id, .. } => document_id.clone(),
        }
    }

    pub fn note(&self) -> Option<String> {
        match self {
            Self::Issued { doc_no, .. } => Some(format!("Issued as {}", doc_no)),
            Self::PaymentApplied { amount_cents, .. } => {
                Some(format!("Payment of {} applied", Money::from_cents(*amount_cents)))
            }
            Self::Voided { reason, .. } => Some(format!("Voided: {reason}")),
            Self::Converted { parent_id, .. } => {
                Some(format!("Converted from parent {}", parent_id.as_str()))
            }
            Self::LineItemAdded { line_item_id, .. } => {
                Some(format!("Line item {} added", line_item_id.as_str()))
            }
            Self::LineItemRemoved { line_item_id, .. } => {
                Some(format!("Line item {} removed", line_item_id.as_str()))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum CustomerEvent {
    Created { customer_id: PrefixedId },
    Updated { customer_id: PrefixedId },
    Deleted { customer_id: PrefixedId },
}

impl CustomerEvent {
    pub fn action(&self) -> &'static str {
        match self {
            Self::Created { .. } => "create",
            Self::Updated { .. } => "update",
            Self::Deleted { .. } => "delete",
        }
    }
    pub fn entity_id(&self) -> PrefixedId {
        match self {
            Self::Created { customer_id }
            | Self::Updated { customer_id }
            | Self::Deleted { customer_id } => customer_id.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ProductEvent {
    Created { product_id: PrefixedId },
    Updated { product_id: PrefixedId },
    Deleted { product_id: PrefixedId },
    StockAdjusted { product_id: PrefixedId, delta_cents: i64 },
}

impl ProductEvent {
    pub fn action(&self) -> &'static str {
        match self {
            Self::Created { .. } => "create",
            Self::Updated { .. } => "update",
            Self::Deleted { .. } => "delete",
            Self::StockAdjusted { .. } => "update",
        }
    }
}

#[derive(Debug, Clone)]
pub enum PaymentEvent {
    Posted { payment_id: PrefixedId, amount_cents: i64 },
    Reversed { payment_id: PrefixedId, reason: String },
}

#[derive(Debug, Clone)]
pub enum StockMovementEvent {
    Recorded { movement_id: PrefixedId, qty: f64 },
    Reversed { movement_id: PrefixedId, reason: String },
}

impl StockMovementEvent {
    pub fn action(&self) -> &'static str {
        match self {
            Self::Recorded { .. } => "create",
            Self::Reversed { .. } => "reverse",
        }
    }
}
