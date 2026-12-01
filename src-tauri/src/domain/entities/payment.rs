use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Money, PaymentMethod, PrefixedId, UtcTimestamp};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Payment {
    pub id: PrefixedId,
    pub business_id: PrefixedId,
    pub document_id: Option<PrefixedId>, // the invoice paid
    pub receipt_id: Option<PrefixedId>,  // the receipt documenting it
    pub customer_id: Option<PrefixedId>,
    pub amount_cents: i64, // positive = cash in; negative = reversal
    pub method: PaymentMethod,
    pub method_note: Option<String>,
    pub paid_at: UtcTimestamp,
    pub reversed_by_id: Option<PrefixedId>,
    pub reversed_at: Option<UtcTimestamp>,
    pub reversed_reason: Option<String>,
    pub created_at: UtcTimestamp,
}

impl Payment {
    pub fn new(
        business_id: PrefixedId,
        document_id: Option<PrefixedId>,
        customer_id: Option<PrefixedId>,
        amount_cents: i64,
        method: PaymentMethod,
        method_note: Option<String>,
        paid_at: UtcTimestamp,
    ) -> Result<Self, DomainError> {
        if amount_cents == 0 {
            return Err(DomainError::Validation("Payment amount must not be zero".into()));
        }
        Ok(Self {
            id: PrefixedId::new_payment(),
            business_id,
            document_id,
            receipt_id: None,
            customer_id,
            amount_cents,
            method,
            method_note,
            paid_at,
            reversed_by_id: None,
            reversed_at: None,
            reversed_reason: None,
            created_at: UtcTimestamp::now(),
        })
    }

    pub fn reverse(&mut self, reason: String, reversal_id: PrefixedId) {
        self.reversed_by_id = Some(reversal_id);
        self.reversed_at = Some(UtcTimestamp::now());
        self.reversed_reason = Some(reason);
    }

    pub fn is_reversed(&self) -> bool {
        self.reversed_at.is_some()
    }

    pub fn effective_amount_cents(&self) -> i64 {
        if self.is_reversed() {
            -self.amount_cents.abs()
        } else {
            self.amount_cents
        }
    }

    pub fn display_amount(&self) -> Money {
        Money::from_cents(self.effective_amount_cents().abs())
    }
}
