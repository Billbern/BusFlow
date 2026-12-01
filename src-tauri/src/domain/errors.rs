use thiserror::Error;

/// Domain errors represent business rule violations, not infrastructure failures.
/// These are thrown by domain entities and application services; infrastructure
/// errors (IO, crypto) are mapped separately at the presentation boundary.
#[derive(Debug, Error, PartialEq, Clone)]
pub enum DomainError {
    #[error("Entity not found: {entity} ({id})")]
    NotFound { entity: String, id: String },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Cannot edit document: document is already issued (status: {0}).")]
    DocumentIsImmutable(String),

    #[error("Invalid state transition from {from} to {to}.")]
    InvalidStateTransition { from: String, to: String },

    #[error("Payment amount exceeds outstanding balance. Total: {total}, Paid: {paid}, Attempted: {attempted}")]
    Overpayment { total: i64, paid: i64, attempted: i64 },

    #[error("Invalid math operation: {0}")]
    InvalidMath(String),

    #[error("Concurrency conflict: {0}")]
    Conflict(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),

    #[error("Crypto error: {0}")]
    Crypto(String),

    #[error("IO error: {0}")]
    Io(String),
}

impl From<&str> for DomainError {
    fn from(s: &str) -> Self {
        DomainError::Validation(s.to_string())
    }
}
