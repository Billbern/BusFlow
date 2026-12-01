use crate::domain::entities::{Document, LineItem};
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{DocumentType, PrefixedId};
use async_trait::async_trait;

#[async_trait]
pub trait DocumentRepository: Send {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Document>, DomainError>;
    async fn find_by_doc_no(
        &mut self,
        business_id: &str,
        doc_type: &str,
        doc_no: &str,
    ) -> Result<Option<Document>, DomainError>;
    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError>;
    async fn claim_next_number(
        &mut self,
        business_id: &str,
        doc_type: &str,
    ) -> Result<String, DomainError>;
    async fn list_for_business(
        &mut self,
        business_id: &str,
        doc_type: Option<DocumentType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Document>, DomainError>;
    async fn list_outstanding_invoices(
        &mut self,
        business_id: &str,
    ) -> Result<Vec<Document>, DomainError>;
    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError>;
    async fn find_ancestors(
        &mut self,
        business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError>;
    async fn find_descendants(
        &mut self,
        business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError>;
    async fn find_line_items(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<LineItem>, DomainError>;
    async fn customer_timeline(
        &mut self,
        business_id: &str,
        customer_id: &str,
    ) -> Result<Vec<crate::application::dtos::TimelineEventDto>, DomainError>;
    async fn search(
        &mut self,
        business_id: &str,
        q: &str,
        limit: i64,
    ) -> Result<Vec<crate::application::dtos::SearchResultDto>, DomainError>;
}
