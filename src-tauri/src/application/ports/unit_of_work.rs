use crate::application::commands::CommandResult;
use crate::application::dtos::*;
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use crate::domain::events::DocumentEvent;
use crate::domain::ports::{
    AuditRepository, CustomerRepository, DocumentRepository, PaymentRepository,
    ProductRepository, StockMovementRepository,
};
use async_trait::async_trait;
use std::sync::Arc;

/// The Unit of Work port creates transaction contexts.
#[async_trait]
pub trait UnitOfWork: Send + Sync {
    async fn begin(&self) -> Result<UoWBox, DomainError>;
}

/// A transaction context provides repository access and commit.
#[async_trait]
pub trait TransactionContext: Send {
    fn documents(&mut self) -> &mut dyn DocumentRepository;
    fn customers(&mut self) -> &mut dyn CustomerRepository;
    fn products(&mut self) -> &mut dyn ProductRepository;
    fn payments(&mut self) -> &mut dyn PaymentRepository;
    fn stock_movements(&mut self) -> &mut dyn StockMovementRepository;
    fn audit_logs(&mut self) -> &mut dyn AuditRepository;

    async fn commit(self: Box<Self>) -> Result<(), DomainError>;

    async fn flush_document_events(
        &mut self,
        doc: &Document,
    ) -> Result<(), DomainError>;
}

pub type UoWBox = Box<dyn TransactionContext>;
pub type ArcUoW = Arc<dyn UnitOfWork>;

/// Helper to build a CommandResult from a DomainResult.
pub fn to_command_result<T>(result: Result<T, DomainError>) -> CommandResult<T> {
    match result {
        Ok(data) => CommandResult::ok(data),
        Err(e) => CommandResult::err(e.to_string()),
    }
}
