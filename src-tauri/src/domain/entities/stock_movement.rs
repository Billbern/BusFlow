use crate::domain::errors::DomainError;
use crate::domain::value_objects::{MovementType, PrefixedId, UtcTimestamp};

#[derive(Debug, Clone, serde::Serialize)]
pub struct StockMovement {
    pub id: PrefixedId,
    pub business_id: PrefixedId,
    pub product_id: PrefixedId,
    pub movement_type: MovementType,
    pub qty: f64, // signed; positive = inbound, negative = outbound
    pub unit_cost_cents: Option<i64>,
    pub document_id: Option<PrefixedId>,
    pub line_item_id: Option<PrefixedId>,
    pub occurred_at: UtcTimestamp,
    pub reversed_by_id: Option<PrefixedId>,
    pub reversed_at: Option<UtcTimestamp>,
    pub reversed_reason: Option<String>,
    pub note: Option<String>,
    pub created_at: UtcTimestamp,
}

impl StockMovement {
    pub fn new(
        business_id: PrefixedId,
        product_id: PrefixedId,
        movement_type: MovementType,
        qty: f64,
        document_id: Option<PrefixedId>,
        line_item_id: Option<PrefixedId>,
        occurred_at: UtcTimestamp,
        note: Option<String>,
    ) -> Result<Self, DomainError> {
        if qty == 0.0 {
            return Err(DomainError::Validation("Movement qty must not be zero".into()));
        }
        // Enforce sign consistency: outbound types carry negative qty, inbound positive.
        let signed_qty = qty.abs() * movement_type.sign() as f64;
        Ok(Self {
            id: PrefixedId::new_stock_movement(),
            business_id,
            product_id,
            movement_type,
            qty: signed_qty,
            unit_cost_cents: None,
            document_id,
            line_item_id,
            occurred_at,
            reversed_by_id: None,
            reversed_at: None,
            reversed_reason: None,
            note,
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

    pub fn is_inbound(&self) -> bool {
        self.qty > 0.0
    }

    pub fn is_outbound(&self) -> bool {
        self.qty < 0.0
    }
}
