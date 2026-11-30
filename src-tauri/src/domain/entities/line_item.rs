use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Money, PrefixedId};

#[derive(Debug, Clone)]
pub struct LineItem {
    pub id: PrefixedId,
    pub document_id: PrefixedId,
    pub product_id: Option<PrefixedId>,
    pub position: i32,
    pub description: String,
    pub qty: f64,
    pub unit_price_cents: i64,
    pub line_disc_pct: f64, // 0..100
    pub line_tax_rate: f64, // percent, e.g. 15.0
    pub line_tax_label: Option<String>,
}

impl LineItem {
    pub fn new(
        document_id: PrefixedId,
        position: i32,
        description: String,
        qty: f64,
        unit_price_cents: i64,
        line_disc_pct: f64,
        line_tax_rate: f64,
        line_tax_label: Option<String>,
    ) -> Result<Self, DomainError> {
        if qty <= 0.0 {
            return Err(DomainError::Validation("Quantity must be positive".into()));
        }
        if !(0.0..=100.0).contains(&line_disc_pct) {
            return Err(DomainError::Validation(
                "Line discount percent must be between 0 and 100".into(),
            ));
        }
        Ok(Self {
            id: PrefixedId::new_line_item(),
            document_id,
            product_id: None,
            position,
            description,
            qty,
            unit_price_cents,
            line_disc_pct,
            line_tax_rate,
            line_tax_label,
        })
    }

    /// Gross subtotal for this line (qty * unit price), in cents.
    pub fn subtotal_cents(&self) -> i64 {
        (self.qty * self.unit_price_cents as f64).round() as i64
    }

    /// Discount amount in cents.
    pub fn discount_cents(&self) -> i64 {
        (self.subtotal_cents() as f64 * (self.line_disc_pct / 100.0)).round() as i64
    }

    /// Subtotal after discount.
    pub fn subtotal_after_disc_cents(&self) -> i64 {
        self.subtotal_cents() - self.discount_cents()
    }

    /// Tax amount in cents, computed on subtotal after discount.
    pub fn tax_cents(&self) -> i64 {
        (self.subtotal_after_disc_cents() as f64 * (self.line_tax_rate / 100.0)).round() as i64
    }

    /// Final line total (subtotal - discount + tax).
    pub fn total_cents(&self) -> i64 {
        self.subtotal_after_disc_cents() + self.tax_cents()
    }

    pub fn with_product(mut self, product_id: PrefixedId) -> Self {
        self.product_id = Some(product_id);
        self
    }
}

#[derive(Debug, Clone)]
pub struct MoneySnapshot {
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

impl MoneySnapshot {
    pub fn from_items(items: &[LineItem]) -> Self {
        let subtotal = items.iter().map(|l| l.subtotal_cents()).sum();
        let discount = items.iter().map(|l| l.discount_cents()).sum();
        let tax = items.iter().map(|l| l.tax_cents()).sum();
        let total = items.iter().map(|l| l.total_cents()).sum();
        Self {
            subtotal_cents: subtotal,
            discount_cents: discount,
            tax_cents: tax,
            total_cents: total,
        }
    }
}
