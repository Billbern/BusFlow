pub mod audit_repo;
pub mod backup_service;
pub mod pdf_service;
pub mod document_repo;

pub use audit_repo::AuditRepository;
pub use document_repo::DocumentRepository;

use crate::domain::entities::{Customer, Payment, Product, StockMovement};
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{MovementType, PaymentMethod, PrefixedId};
use async_trait::async_trait;

#[async_trait]
pub trait CustomerRepository: Send {
    async fn find_by_id(&self, id: &str) -> Result<Option<Customer>, DomainError>;
    async fn find_walkin(&self, business_id: &str) -> Result<Option<Customer>, DomainError>;
    async fn save(&mut self, customer: &mut Customer) -> Result<(), DomainError>;
    async fn list_for_business(
        &self,
        business_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Customer>, DomainError>;
    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError>;
    async fn get_balance_cents(&self, business_id: &str, customer_id: &str) -> Result<i64, DomainError>;
}

#[async_trait]
pub trait ProductRepository: Send {
    async fn find_by_id(&self, id: &str) -> Result<Option<Product>, DomainError>;
    async fn save(&mut self, product: &mut Product) -> Result<(), DomainError>;
    async fn list_for_business(
        &self,
        business_id: &str,
        include_inactive: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Product>, DomainError>;
    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError>;
    async fn recompute_stock(&mut self, product_id: &str) -> Result<(), DomainError>;
}

#[async_trait]
pub trait PaymentRepository: Send {
    async fn find_by_id(&self, id: &str) -> Result<Option<Payment>, DomainError>;
    async fn save(&mut self, payment: &mut Payment) -> Result<(), DomainError>;
    async fn list_for_document(
        &self,
        document_id: &str,
    ) -> Result<Vec<Payment>, DomainError>;
    async fn list_for_customer(
        &self,
        business_id: &str,
        customer_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Payment>, DomainError>;
    async fn reverse(&mut self, id: &str, reason: String, reversal_id: &str)
        -> Result<(), DomainError>;
}

#[async_trait]
pub trait StockMovementRepository: Send {
    async fn find_by_id(&self, id: &str) -> Result<Option<StockMovement>, DomainError>;
    async fn save(&mut self, movement: &mut StockMovement) -> Result<(), DomainError>;
    async fn list_for_product(
        &self,
        business_id: &str,
        product_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<StockMovement>, DomainError>;
    async fn list_for_document(
        &self,
        document_id: &str,
    ) -> Result<Vec<StockMovement>, DomainError>;
    async fn reverse(&mut self, id: &str, reason: String, reversal_id: &str)
        -> Result<(), DomainError>;
    async fn product_trace(
        &self,
        business_id: &str,
        product_id: &str,
    ) -> Result<Vec<crate::application::dtos::ProductTraceEventDto>, DomainError>;
}
