use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Money, PrefixedId};

#[derive(Debug, Clone, serde::Serialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_item_total_calculation() {
        let li = LineItem::new(
            PrefixedId::new_document(),
            0,
            "Widget".to_string(),
            2.0,
            5000, // $50.00
            10.0, // 10% discount
            10.0, // 10% tax
            None,
        )
        .unwrap();

        // subtotal = 2 * 5000 = 10000
        assert_eq!(li.subtotal_cents(), 10000);
        // discount = 10000 * 10% = 1000
        assert_eq!(li.discount_cents(), 1000);
        // subtotal after disc = 10000 - 1000 = 9000
        assert_eq!(li.subtotal_after_disc_cents(), 9000);
        // tax = 9000 * 10% = 900
        assert_eq!(li.tax_cents(), 900);
        // total = 9000 + 900 = 9900
        assert_eq!(li.total_cents(), 9900);
    }

    #[test]
    fn line_item_validation_rejects_zero_qty() {
        let res = LineItem::new(
            PrefixedId::new_document(),
            0,
            "Test".to_string(),
            0.0,
            1000,
            0.0,
            0.0,
            None,
        );
        assert!(res.is_err());
    }

    #[test]
    fn line_item_validation_rejects_discount_over_100() {
        let res = LineItem::new(
            PrefixedId::new_document(),
            0,
            "Test".to_string(),
            1.0,
            1000,
            150.0, // > 100%
            0.0,
            None,
        );
        assert!(res.is_err());
    }

    #[test]
    fn money_snapshot_from_items() {
        let li1 = LineItem::new(
            PrefixedId::new_document(),
            0,
            "Item 1".to_string(),
            1.0,
            10000,
            0.0,
            0.0,
            None,
        )
        .unwrap();
        let li2 = LineItem::new(
            PrefixedId::new_document(),
            1,
            "Item 2".to_string(),
            2.0,
            5000,
            0.0,
            0.0,
            None,
        )
        .unwrap();

        let snapshot = MoneySnapshot::from_items(&[li1, li2]);
        // subtotal = 10000 + 10000 = 20000
        assert_eq!(snapshot.subtotal_cents, 20000);
        assert_eq!(snapshot.total_cents, 20000);
    }
}
