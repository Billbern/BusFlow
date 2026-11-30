use crate::application::commands::*;
use crate::application::dtos::*;
use crate::domain::errors::DomainError;
use crate::domain::events::DocumentEvent;
use crate::domain::ports::{
    AuditRepository, CustomerRepository, DocumentRepository, PaymentRepository,
    ProductRepository, StockMovementRepository,
};
use async_trait::async_trait;
use std::sync::Arc;

/// The Unit of Work port groups all repository ports behind a single transaction
/// boundary. Application services depend on this trait, never on SQLite directly.
#[async_trait]
pub trait UnitOfWork: Send + Sync {
    fn documents(&mut self) -> &mut dyn DocumentRepository;
    fn customers(&mut self) -> &mut dyn CustomerRepository;
    fn products(&mut self) -> &mut dyn ProductRepository;
    fn payments(&mut self) -> &mut dyn PaymentRepository;
    fn stock_movements(&mut self) -> &mut dyn StockMovementRepository;
    fn audit_logs(&mut self) -> &mut dyn AuditRepository;

    /// Commit the transaction. If not called, all changes roll back on drop.
    async fn commit(self: Box<Self>) -> Result<(), DomainError>;

    /// Flush all uncommitted domain events from a document into the audit log.
    async fn flush_document_events(
        &mut self,
        doc: &Document,
    ) -> Result<(), DomainError>;
}

pub type UoWBox = Box<dyn UnitOfWork>;
pub type ArcUoW = Arc<dyn UnitOfWork>;

/// Helper to build a CommandResult from a DomainResult.
pub fn to_command_result<T>(result: Result<T, DomainError>) -> CommandResult<T> {
    match result {
        Ok(data) => CommandResult::ok(data),
        Err(e) => CommandResult::err(e.to_string()),
    }
}
