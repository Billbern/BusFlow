use crate::domain::errors::DomainError;

/// Document status lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum DocumentStatus {
    #[default]
    Draft,
    Sent,
    Partial,
    Paid,
    Void,
    // Quotation-specific terminal states
    Accepted,
    Rejected,
    Expired,
}

impl DocumentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Partial => "partial",
            Self::Paid => "paid",
            Self::Void => "void",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, DomainError> {
        match s {
            "draft" => Ok(Self::Draft),
            "sent" => Ok(Self::Sent),
            "partial" => Ok(Self::Partial),
            "paid" => Ok(Self::Paid),
            "void" => Ok(Self::Void),
            "accepted" => Ok(Self::Sent), // Terminal quotation states map to Sent for storage
            "rejected" => Ok(Self::Sent),
            "expired" => Ok(Self::Sent),
            _ => Err(DomainError::Validation(format!("Unknown document status: {s}"))),
        }
    }

    pub fn validate_transition(&self, target: DocumentStatus) -> Result<(), DomainError> {
        let is_valid = match (self, target) {
            (Self::Draft, Self::Sent) => true,
            (Self::Sent, Self::Partial) => true,
            (Self::Sent, Self::Paid) => true,
            (Self::Partial, Self::Partial) => true,
            (Self::Partial, Self::Paid) => true,
            (Self::Sent, Self::Void) => true,
            (Self::Partial, Self::Void) => true,
            (Self::Draft, Self::Void) => true,
            (Self::Sent, Self::Accepted) => true,
            (Self::Sent, Self::Rejected) => true,
            (Self::Sent, Self::Expired) => true,
            _ => false,
        };
        if is_valid {
            Ok(())
        } else {
            Err(DomainError::InvalidStateTransition {
                from: self.as_str().to_string(),
                to: target.as_str().to_string(),
            })
        }
    }

    pub fn accepts_payment(&self) -> bool {
        matches!(self, Self::Sent | Self::Partial)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_payment_for_sent_and_partial() {
        assert!(DocumentStatus::Sent.accepts_payment());
        assert!(DocumentStatus::Partial.accepts_payment());
        assert!(!DocumentStatus::Draft.accepts_payment());
        assert!(!DocumentStatus::Paid.accepts_payment());
        assert!(!DocumentStatus::Void.accepts_payment());
    }

    #[test]
    fn valid_transition_draft_to_sent() {
        assert!(DocumentStatus::Draft
            .validate_transition(DocumentStatus::Sent)
            .is_ok());
    }

    #[test]
    fn invalid_transition_draft_to_paid() {
        assert!(DocumentStatus::Draft
            .validate_transition(DocumentStatus::Paid)
            .is_err());
    }

    #[test]
    fn valid_transition_sent_to_void() {
        assert!(DocumentStatus::Sent
            .validate_transition(DocumentStatus::Void)
            .is_ok());
    }

    #[test]
    fn as_str_returns_correct_values() {
        assert_eq!(DocumentStatus::Draft.as_str(), "draft");
        assert_eq!(DocumentStatus::Sent.as_str(), "sent");
        assert_eq!(DocumentStatus::Paid.as_str(), "paid");
        assert_eq!(DocumentStatus::Void.as_str(), "void");
        assert_eq!(DocumentStatus::Accepted.as_str(), "accepted");
        assert_eq!(DocumentStatus::Rejected.as_str(), "rejected");
        assert_eq!(DocumentStatus::Expired.as_str(), "expired");
    }
}

impl std::fmt::Display for DocumentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}