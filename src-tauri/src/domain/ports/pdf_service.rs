use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait PdfService: Send + Sync {
    async fn render_document(&self, doc: &Document) -> Result<Vec<u8>, DomainError>;
}
