use crate::domain::errors::DomainError;
use serde::{Deserialize, Serialize};

/// Monetary amount in cents (integer, smallest currency unit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(pub i64);

impl Money {
    pub fn from_cents(cents: i64) -> Self {
        Self(cents)
    }

    pub fn as_cents(&self) -> i64 {
        self.0
    }

    pub fn as_str(&self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let a = self.0.abs();
        format!("{}{}.{:02}", sign, a / 100, a % 100)
    }

    pub fn zero() -> Self {
        Self(0)
    }
}

impl Default for Money {
    fn default() -> Self {
        Self::zero()
    }
}

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<i64> for Money {
    type Error = DomainError;

    fn try_from(cents: i64) -> Result<Self, Self::Error> {
        Ok(Self(cents))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_as_str_formats_correctly() {
        assert_eq!(Money::from_cents(10000).as_str(), "100.00");
        assert_eq!(Money::from_cents(500).as_str(), "5.00");
        assert_eq!(Money::from_cents(0).as_str(), "0.00");
        assert_eq!(Money::from_cents(-2500).as_str(), "-25.00");
    }

    #[test]
    fn money_zero() {
        assert_eq!(Money::zero().as_cents(), 0);
    }

    #[test]
    fn money_comparison() {
        assert!(Money::from_cents(200) > Money::from_cents(100));
        assert!(Money::from_cents(100) < Money::from_cents(200));
        assert_eq!(Money::from_cents(100), Money::from_cents(100));
    }
}