use crate::domain::errors::DomainError;

/// Movement type for the stock ledger (append-only, signed qty).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementType {
    InPurchase,
    InReturn,
    InAdjustment,
    InTransfer,
    OutSale,
    OutDamage,
    OutAdjustment,
    OutTransfer,
}

impl MovementType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InPurchase => "in_purchase",
            Self::InReturn => "in_return",
            Self::InAdjustment => "in_adjustment",
            Self::InTransfer => "in_transfer",
            Self::OutSale => "out_sale",
            Self::OutDamage => "out_damage",
            Self::OutAdjustment => "out_adjustment",
            Self::OutTransfer => "out_transfer",
        }
    }

    /// Signed multiplier applied to qty (+1 for inbound, -1 for outbound).
    pub fn sign(&self) -> i8 {
        match self {
            Self::InPurchase
            | Self::InReturn
            | Self::InAdjustment
            | Self::InTransfer => 1,
            Self::OutSale | Self::OutDamage | Self::OutAdjustment | Self::OutTransfer => -1,
        }
    }

    pub fn from_str(s: &str) -> Result<Self, DomainError> {
        match s {
            "in_purchase" => Ok(Self::InPurchase),
            "in_return" => Ok(Self::InReturn),
            "in_adjustment" => Ok(Self::InAdjustment),
            "in_transfer" => Ok(Self::InTransfer),
            "out_sale" => Ok(Self::OutSale),
            "out_damage" => Ok(Self::OutDamage),
            "out_adjustment" => Ok(Self::OutAdjustment),
            "out_transfer" => Ok(Self::OutTransfer),
            _ => Err(DomainError::Validation(format!("Unknown movement type: {s}"))),
        }
    }
}

impl std::str::FromStr for MovementType {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str(s)
    }
}

impl serde::Serialize for MovementType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for MovementType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        MovementType::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl std::fmt::Display for MovementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
