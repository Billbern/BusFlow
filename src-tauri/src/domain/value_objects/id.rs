use crate::domain::errors::DomainError;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Prefixed ID (Stripe/ULID style). A prefixed ID encodes its entity type so
/// that `doc_01j...` is instantly recognizable in logs and traces.
///
/// Under the hood we use UUIDv7 (time-sortable) per PRD DB-P2, with a type
/// prefix added for debuggability per the revisions blueprint.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PrefixedId(pub String);

impl PrefixedId {
    pub fn new_document() -> Self {
        Self(format!("doc_{}", Uuid::now_v7().simple()))
    }
    pub fn new_customer() -> Self {
        Self(format!("cus_{}", Uuid::now_v7().simple()))
    }
    pub fn new_product() -> Self {
        Self(format!("prd_{}", Uuid::now_v7().simple()))
    }
    pub fn new_payment() -> Self {
        Self(format!("pay_{}", Uuid::now_v7().simple()))
    }
    pub fn new_line_item() -> Self {
        Self(format!("li_{}", Uuid::now_v7().simple()))
    }
    pub fn new_stock_movement() -> Self {
        Self(format!("smv_{}", Uuid::now_v7().simple()))
    }
    pub fn new_audit_event() -> Self {
        Self(format!("aud_{}", Uuid::now_v7().simple()))
    }
    pub fn new_backup() -> Self {
        Self(format!("bkp_{}", Uuid::now_v7().simple()))
    }

    pub fn parse(id: &str) -> Result<Self, DomainError> {
        if id.is_empty() {
            return Err(DomainError::Validation("ID must not be empty".into()));
        }
        Ok(Self(id.to_string()))
    }

    pub fn prefix(&self) -> &str {
        self.0.split('_').next().unwrap_or(&self.0)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for PrefixedId {
    fn default() -> Self {
        Self(format!("doc_{}", Uuid::now_v7().simple()))
    }
}

impl std::fmt::Display for PrefixedId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl serde::Serialize for PrefixedId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for PrefixedId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        PrefixedId::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// UTC timestamp used everywhere (DB-P3). Stored as ISO-8601 text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtcTimestamp(pub DateTime<Utc>);

impl UtcTimestamp {
    pub fn now() -> Self {
        Self(Utc::now())
    }

    pub fn to_iso8601(&self) -> String {
        self.0.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    }
}

impl From<DateTime<Utc>> for UtcTimestamp {
    fn from(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }
}

impl serde::Serialize for UtcTimestamp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_iso8601())
    }
}

impl<'de> serde::Deserialize<'de> for UtcTimestamp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        DateTime::parse_from_rfc3339(&s)
            .map(|dt| Self(dt.with_timezone(&Utc)))
            .map_err(serde::de::Error::custom)
    }
}
