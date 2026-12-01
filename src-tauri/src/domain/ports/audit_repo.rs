use crate::domain::entities::payment::Payment;
use crate::domain::entities::stock_movement::StockMovement;
use crate::domain::events::DocumentEvent;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::PrefixedId;
use async_trait::async_trait;

/// A generic audit record. The application layer builds this from domain events.
#[derive(Debug, Clone)]
pub struct AuditRecord {
    pub business_id: String,
    pub entity_type: String, // business | customer | product | document | line_item | payment | stock_movement
    pub entity_id: String,
    pub action: String, // create | update | issue | void | delete | restore | reverse | convert | pay
    pub actor: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    pub note: Option<String>,
    pub device_origin: String,
}

#[async_trait]
pub trait AuditRepository: Send {
    /// Records a document domain event into the append-only audit log.
    async fn record_document_event(
        &mut self,
        business_id: &str,
        entity_id: &str,
        event: DocumentEvent,
    ) -> Result<(), DomainError>;
    /// Generic audit record (used for customer/product/payment/stock events).
    async fn record(&mut self, record: AuditRecord) -> Result<(), DomainError>;
    async fn list_for_business(
        &mut self,
        business_id: &str,
        entity_type: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<crate::infrastructure::db::sqlite::models::AuditEventRow>, DomainError>;
    async fn list_for_entity(
        &mut self,
        entity_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<crate::infrastructure::db::sqlite::models::AuditEventRow>, DomainError>;
}
