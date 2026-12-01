use crate::domain::errors::DomainError;
use crate::domain::value_objects::{PrefixedId, UtcTimestamp};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Product {
    pub id: PrefixedId,
    pub business_id: PrefixedId,
    pub name: String,
    pub sku: Option<String>,
    pub default_price_cents: i64,
    pub unit: String,
    pub track_stock: bool,
    pub stock_qty: f64, // cache; recomputed in same tx as movements
    pub is_active: bool,
    pub created_at: UtcTimestamp,
    pub updated_at: UtcTimestamp,
    pub deleted_at: Option<UtcTimestamp>,
}

impl Product {
    pub fn new(
        business_id: PrefixedId,
        name: String,
        sku: Option<String>,
        default_price_cents: i64,
        unit: String,
        track_stock: bool,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Product name is required".into()));
        }
        if let Some(ref sku) = sku {
            if sku.trim().is_empty() {
                return Err(DomainError::Validation("SKU must not be empty if provided".into()));
            }
        }
        Ok(Self {
            id: PrefixedId::new_product(),
            business_id,
            name: name.trim().to_string(),
            sku: sku.map(|s| s.trim().to_string()),
            default_price_cents,
            unit: if unit.is_empty() { "pcs".into() } else { unit },
            track_stock,
            stock_qty: 0.0,
            is_active: true,
            created_at: UtcTimestamp::now(),
            updated_at: UtcTimestamp::now(),
            deleted_at: None,
        })
    }

    pub fn update_details(
        &mut self,
        name: String,
        sku: Option<String>,
        default_price_cents: i64,
        unit: String,
        track_stock: bool,
    ) -> Result<(), DomainError> {
        if self.deleted_at.is_some() {
            return Err(DomainError::Validation("Product is deleted".into()));
        }
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Product name is required".into()));
        }
        self.name = name.trim().to_string();
        self.sku = sku.map(|s| s.trim().to_string());
        self.default_price_cents = default_price_cents;
        self.unit = if unit.is_empty() { "pcs".into() } else { unit };
        self.track_stock = track_stock;
        self.updated_at = UtcTimestamp::now();
        Ok(())
    }

    pub fn adjust_stock(&mut self, delta: f64) {
        self.stock_qty = (self.stock_qty + delta).max(0.0);
        self.updated_at = UtcTimestamp::now();
    }

    pub fn soft_delete(&mut self) {
        self.deleted_at = Some(UtcTimestamp::now());
        self.updated_at = UtcTimestamp::now();
    }
}
