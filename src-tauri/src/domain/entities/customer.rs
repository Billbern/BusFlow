use crate::domain::errors::DomainError;
use crate::domain::value_objects::{PrefixedId, UtcTimestamp};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Customer {
    pub id: PrefixedId,
    pub business_id: PrefixedId,
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub address_line1: Option<String>,
    pub address_line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub notes: Option<String>,
    pub is_walkin: bool,
    pub created_at: UtcTimestamp,
    pub updated_at: UtcTimestamp,
    pub deleted_at: Option<UtcTimestamp>,
}

impl Customer {
    pub fn new(
        business_id: PrefixedId,
        name: String,
        is_walkin: bool,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Customer name is required".into()));
        }
        Ok(Self {
            id: PrefixedId::new_customer(),
            business_id,
            name: name.trim().to_string(),
            phone: None,
            whatsapp: None,
            email: None,
            address_line1: None,
            address_line2: None,
            city: None,
            state: None,
            postal_code: None,
            country: None,
            notes: None,
            is_walkin,
            created_at: UtcTimestamp::now(),
            updated_at: UtcTimestamp::now(),
            deleted_at: None,
        })
    }

    pub fn update_profile(
        &mut self,
        name: String,
        phone: Option<String>,
        email: Option<String>,
        notes: Option<String>,
    ) -> Result<(), DomainError> {
        if self.deleted_at.is_some() {
            return Err(DomainError::Validation("Customer is deleted".into()));
        }
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Customer name is required".into()));
        }
        self.name = name.trim().to_string();
        self.phone = phone;
        self.email = email;
        self.notes = notes;
        self.updated_at = UtcTimestamp::now();
        Ok(())
    }

    pub fn soft_delete(&mut self) {
        self.deleted_at = Some(UtcTimestamp::now());
        self.updated_at = UtcTimestamp::now();
    }

    pub fn is_walkin(&self) -> bool {
        self.is_walkin
    }
}
