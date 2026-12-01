use std::sync::Arc;

use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::application::ports::UnitOfWork;
use crate::domain::entities::Customer;
use crate::domain::errors::DomainError;
use crate::domain::events::CustomerEvent;
use crate::domain::value_objects::PrefixedId;
use serde_json;

pub struct CustomerService {
    uow: Arc<dyn UnitOfWork>,
}

impl CustomerService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn create(
        &self,
        business_id: &str,
        cmd: CreateCustomerCommand,
    ) -> Result<CustomerDto, DomainError> {
        let bid = PrefixedId::parse(business_id)?;
        let mut tx = self.uow.begin().await?;
        let mut customer = Customer::new(bid.clone(), cmd.name.clone(), cmd.is_walkin)?;
        customer.phone = cmd.phone;
        customer.whatsapp = cmd.whatsapp;
        customer.email = cmd.email;
        customer.address_line1 = cmd.address_line1;
        customer.address_line2 = cmd.address_line2;
        customer.city = cmd.city;
        customer.state = cmd.state;
        customer.postal_code = cmd.postal_code;
        customer.country = cmd.country;
        customer.notes = cmd.notes;

        tx.customers().save(&mut customer).await?;
        let after_json = serde_json::to_string(&customer).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: bid.to_string(),
                entity_type: "customer".into(),
                entity_id: customer.id.as_str().to_string(),
                action: CustomerEvent::Created { customer_id: customer.id.clone() }.action().into(),
                actor: "owner".into(),
                before_json: None,
                after_json,
                note: None,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(customer_to_dto(&customer, 0))
    }

    pub async fn update(
        &self,
        business_id: &str,
        cmd: UpdateCustomerCommand,
    ) -> Result<CustomerDto, DomainError> {
        let cid = PrefixedId::parse(&cmd.customer_id)?;
        let mut tx = self.uow.begin().await?;
        let mut customer = tx
            .customers()
            .find_by_id(cid.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "customer".into(),
                id: cmd.customer_id.clone(),
            })?;
        customer.update_profile(cmd.name, cmd.phone, cmd.email, cmd.notes)?;
        customer.address_line1 = cmd.address_line1;
        customer.address_line2 = cmd.address_line2;
        customer.city = cmd.city;
        customer.state = cmd.state;
        customer.postal_code = cmd.postal_code;
        customer.country = cmd.country;
        let before_json = serde_json::to_string(&customer).ok();
        tx.customers().save(&mut customer).await?;
        let after_json = serde_json::to_string(&customer).ok();
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: cid.to_string(),
                entity_type: "customer".into(),
                entity_id: customer.id.as_str().to_string(),
                action: CustomerEvent::Updated { customer_id: customer.id.clone() }.action().into(),
                actor: "owner".into(),
                before_json,
                after_json,
                note: None,
                device_origin: "desktop".into(),
            })
            .await?;
        tx.commit().await?;
        Ok(customer_to_dto(&customer, 0))
    }

    pub async fn list(
        &self,
        business_id: &str,
    ) -> Result<Vec<CustomerDto>, DomainError> {
        let mut tx = self.uow.begin().await?;
        let customers = tx.customers().list_for_business(business_id, 1000, 0).await?;
        tx.commit().await?;
        Ok(customers.into_iter().map(|c| customer_to_dto(&c, 0)).collect())
    }

    pub async fn soft_delete(
        &self,
        business_id: &str,
        customer_id: &str,
    ) -> Result<(), DomainError> {
        let cid = PrefixedId::parse(customer_id)?;
        let mut tx = self.uow.begin().await?;
        let customer = tx
            .customers()
            .find_by_id(cid.as_str())
            .await?
            .ok_or_else(|| DomainError::NotFound {
                entity: "customer".into(),
                id: customer_id.to_string(),
            })?;
        let before_json = serde_json::to_string(&customer).ok();
        tx.customers().soft_delete(customer_id).await?;
        tx.audit_logs()
            .record(crate::domain::ports::audit_repo::AuditRecord {
                business_id: business_id.to_string(),
                entity_type: "customer".into(),
                entity_id: customer_id.to_string(),
                action: CustomerEvent::Deleted { customer_id: cid }.action().into(),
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
}

fn customer_to_dto(c: &Customer, balance_cents: i64) -> CustomerDto {
    CustomerDto {
        id: c.id.as_str().to_string(),
        name: c.name.clone(),
        phone: c.phone.clone(),
        whatsapp: c.whatsapp.clone(),
        email: c.email.clone(),
        is_walkin: c.is_walkin,
        balance_cents,
        created_at: c.created_at.to_iso8601(),
        updated_at: c.updated_at.to_iso8601(),
        deleted_at: c.deleted_at.as_ref().map(|d| d.to_iso8601()),
    }
}
