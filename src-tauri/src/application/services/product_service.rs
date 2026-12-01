use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::application::ports::UnitOfWork;
use crate::domain::entities::Product;
use crate::domain::errors::DomainError;
use crate::domain::events::ProductEvent;
use crate::domain::value_objects::PrefixedId;
use serde_json;

pub struct ProductService {
    uow: Arc<dyn UnitOfWork>,
}

impl ProductService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn create(
        &self,
        business_id: &str,
        cmd: CreateProductCommand,
    ) -> Result<ProductDto, DomainError> {
        let bid = PrefixedId::parse(business_id)?;
        let mut tx = self.uow.begin().await?;
        let mut product = Product::new(
            bid.clone(),
            cmd.name.clone(),
            cmd.sku,
            cmd.default_price_cents,
            cmd.unit,
            cmd.track_stock,
        )?;
        tx.products().save(&mut product).await?;
        let after_json = serde_json::to_string(&product).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: bid.to_string(),
                entity_type: "product".into(),
                entity_id: product.id.as_str().to_string(),
                action: ProductEvent::Created { product_id: product.id.clone() }.action().into(),
                actor: "owner".into(),
                before_json: None,
                after_json,
                note: None,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(product_to_dto(&product))
    }

    pub async fn update(
        &self,
        business_id: &str,
        cmd: UpdateProductCommand,
    ) -> Result<ProductDto, DomainError> {
        let pid = PrefixedId::parse(&cmd.product_id)?;
        let mut tx = self.uow.begin().await?;
        let mut product = tx
            .products()
            .find_by_id(pid.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "product".into(),
                id: cmd.product_id.clone(),
            })?;
        product.update_details(
            cmd.name,
            cmd.sku,
            cmd.default_price_cents,
            cmd.unit,
            cmd.track_stock,
        )?;
        let before_json = serde_json::to_string(&product).ok();
        tx.products().save(&mut product).await?;
        let after_json = serde_json::to_string(&product).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: business_id.to_string(),
                entity_type: "product".into(),
                entity_id: product.id.as_str().to_string(),
                action: ProductEvent::Updated { product_id: product.id.clone() }.action().into(),
                actor: "owner".into(),
                before_json,
                after_json,
                note: None,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(product_to_dto(&product))
    }

    pub async fn list(
        &self,
        business_id: &str,
        include_inactive: bool,
    ) -> Result<Vec<ProductDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let products = tx
            .products()
            .list_for_business(business_id, include_inactive, 1000, 0)
            .await?;
        tx.commit().await?;
        Ok(products
            .into_iter()
            .map(|p| product_to_dto(&p))
            .collect())
    }

    pub async fn soft_delete(
        &self,
        business_id: &str,
        product_id: &str,
    ) -> Result<(), DomainError> {
        let pid = PrefixedId::parse(product_id)?;
        let mut tx = self.uow.begin().await?;
        let product = tx
            .products()
            .find_by_id(pid.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "product".into(),
                id: product_id.to_string(),
            })?;
        let before_json = serde_json::to_string(&product).ok();
        tx.products().soft_delete(product_id).await?;
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: business_id.to_string(),
                entity_type: "product".into(),
                entity_id: product_id.to_string(),
                action: ProductEvent::Deleted { product_id: pid }.action().into(),
                actor: "owner".into(),
                before_json,
                after_json: None,
                note: None,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn recompute_stock(
        &self,
        _business_id: &str,
        product_id: &str,
    ) -> Result<f64, DomainError> {
        let mut tx = self.uow.begin().await?;
        tx.products().recompute_stock(product_id).await?;
        let product = tx
            .products()
            .find_by_id(product_id)
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "product".into(),
                id: product_id.to_string(),
            })?;
        tx.commit().await?;
        Ok(product.stock_qty)
    }
}

fn product_to_dto(p: &Product) -> ProductDto {
    ProductDto {
        id: p.id.as_str().to_string(),
        name: p.name.clone(),
        sku: p.sku.clone(),
        default_price_cents: p.default_price_cents,
        unit: p.unit.clone(),
        track_stock: p.track_stock,
        stock_qty: p.stock_qty,
        is_active: p.is_active,
        created_at: p.created_at.to_iso8601(),
        updated_at: p.updated_at.to_iso8601(),
        deleted_at: p.deleted_at.as_ref().map(|d| d.to_iso8601()),
    }
}
