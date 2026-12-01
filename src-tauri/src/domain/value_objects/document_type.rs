use crate::domain::errors::DomainError;

/// Document type: quotation, invoice, or receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocumentType {
    #[default]
    Quotation,
    Invoice,
    Receipt,
}

impl DocumentType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Quotation => "quotation",
            Self::Invoice => "invoice",
            Self::Receipt => "receipt",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, DomainError> {
        match s {
            "quotation" => Ok(Self::Quotation),
            "invoice" => Ok(Self::Invoice),
            "receipt" => Ok(Self::Receipt),
            _ => Err(DomainError::Validation(format!("Unknown document type: {s}"))),
        }
    }
}

impl std::str::FromStr for DocumentType {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str(s)
    }
}

impl DocumentType {
    pub fn prefix(&self) -> &'static str {
        match self {
            Self::Quotation => "QTN",
            Self::Invoice => "INV",
            Self::Receipt => "RCP",
        }
    }
}

impl serde::Serialize for DocumentType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for DocumentType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        DocumentType::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl std::fmt::Display for DocumentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
