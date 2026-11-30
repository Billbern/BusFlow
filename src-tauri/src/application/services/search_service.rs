use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::UnitOfWork;
use crate::domain::errors::DomainError;

pub struct SearchService {
    uow: Arc<dyn UnitOfWork>,
}

impl SearchService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn search(
        &self,
        business_id: &str,
        cmd: SearchCommand,
    ) -> Result<Vec<SearchResultDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let limit = cmd.limit.unwrap_or(50);
        let results = tx
            .documents()
            .search(business_id, &cmd.q, limit)
            .await?;
        tx.commit().await?;
        Ok(results)
    }
}
