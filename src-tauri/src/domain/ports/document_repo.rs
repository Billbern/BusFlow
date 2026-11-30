use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{DocumentType, PrefixedId};
use async_trait::async_trait;

#[async_trait]
pub trait DocumentRepository: Send + Sync {
    async fn find_by_id(&self, id: &str) -> Result<Option<Document>, DomainError>;
    async fn find_by_doc_no(
        &self,
        business_id: &str,
        doc_type: &str,
        doc_no: &str,
    ) -> Result<Option<Document>, DomainError>;
    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError>;
    async fn claim_next_number(
        &self,
        business_id: &str,
        doc_type: &str,
    ) -> Result<String, DomainError>;
    async fn list_for_business(
        &self,
        business_id: &str,
        doc_type: Option<DocumentType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Document>, DomainError>;
    async fn list_outstanding_invoices(
        &self,
        business_id: &str,
    ) -> Result<Vec<Document>, DomainError>;
    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError>;
}
