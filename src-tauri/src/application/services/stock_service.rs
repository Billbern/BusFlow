use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::application::ports::UnitOfWork;
use crate::domain::errors::DomainError;
use crate::domain::events::StockMovementEvent;
use crate::domain::value_objects::{MovementType, PrefixedId};
use serde_json;

pub struct StockService {
    uow: Arc<dyn UnitOfWork>,
}

impl StockService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn record_movement(
        &self,
        business_id: &str,
        cmd: RecordStockMovementCommand,
    ) -> Result<StockMovementDto, DomainError> {
        let bid = PrefixedId::parse(business_id)?;
        let pid = PrefixedId::parse(&cmd.product_id)?;
        let movement_type: MovementType = MovementType::from_str(&cmd.movement_type)
            .map_err(|e: DomainError| e)?;
        let occurred_at = cmd
            .occurred_at
            .as_deref()
            .map(|s| parse_utc(s))
            .transpose()?
            .unwrap_or_else(crate::domain::value_objects::UtcTimestamp::now);

        let mut tx = self.uow.begin().await?;
        let mut movement = crate::domain::entities::StockMovement::new(
            bid.clone(),
            pid,
            movement_type,
            cmd.qty,
            cmd.document_id.as_ref().and_then(|d| PrefixedId::parse(d).ok()),
            cmd.line_item_id.as_ref().and_then(|d| PrefixedId::parse(d).ok()),
            occurred_at,
            cmd.note.clone(),
        )?;
        tx.stock_movements().save(&mut movement).await?;
        // Recompute product stock cache
        tx.products().recompute_stock(&cmd.product_id).await?;
        let after_json = serde_json::to_string(&movement).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: bid.to_string(),
                entity_type: "stock_movement".into(),
                entity_id: movement.id.as_str().to_string(),
                action: StockMovementEvent::Recorded {
                    movement_id: movement.id.clone(),
                    qty: movement.qty,
                }
                .action()
                .into(),
                actor: "owner".into(),
                before_json: None,
                after_json,
                note: cmd.note,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(stock_movement_to_dto(&movement))
    }

    pub async fn reverse_movement(
        &self,
        business_id: &str,
        cmd: ReverseStockMovementCommand,
    ) -> Result<(), DomainError> {
        let bid = PrefixedId::parse(business_id)?;
        let mut tx = self.uow.begin().await?;
        let movement = tx
            .stock_movements()
            .find_by_id(&cmd.movement_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "stock_movement".into(),
                id: cmd.movement_id.clone(),
            })?;
        let before_json = serde_json::to_string(&movement).ok();
        tx.stock_movements()
            .reverse(&cmd.movement_id, cmd.reason.clone(), &format!("rev_{}", cmd.movement_id))
            .await?;
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: bid.to_string(),
                entity_type: "stock_movement".into(),
                entity_id: cmd.movement_id.clone(),
                action: StockMovementEvent::Reversed {
                    movement_id: PrefixedId::parse(&cmd.movement_id)?,
                    reason: cmd.reason.clone(),
                }
                .action()
                .into(),
                actor: "owner".into(),
                before_json,
                after_json: None,
                note: Some(cmd.reason),
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_for_product(
        &self,
        business_id: &str,
        product_id: &str,
    ) -> Result<Vec<StockMovementDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let movements = tx
            .stock_movements()
            .list_for_product(business_id, product_id, 1000, 0)
            .await?;
        tx.commit().await?;
        Ok(movements
            .into_iter()
            .map(|sm| stock_movement_to_dto(&sm))
            .collect())
    }
}

fn parse_utc(s: &str) -> Result<crate::domain::value_objects::UtcTimestamp, DomainError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| crate::domain::value_objects::UtcTimestamp(dt.with_timezone(&chrono::Utc)))
        .map_err(|_| DomainError::Validation(format!("Invalid timestamp: {s}")))
}

fn stock_movement_to_dto(
    sm: &crate::domain::entities::stock_movement::StockMovement,
) -> StockMovementDto {
    StockMovementDto {
        id: sm.id.as_str().to_string(),
        product_id: sm.product_id.as_str().to_string(),
        product_name: None,
        movement_type: sm.movement_type.as_str().to_string(),
        qty: sm.qty,
        document_id: sm.document_id.as_ref().map(|d| d.as_str().to_string()),
        occurred_at: sm.occurred_at.to_iso8601(),
        reversed_at: sm.reversed_at.as_ref().map(|d| d.to_iso8601()),
        note: sm.note.clone(),
    }
}
