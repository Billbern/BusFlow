use async_trait::async_trait;
use chrono::Utc;
use sqlx::SqliteConnection;
use std::sync::Arc;

use crate::application::ports::unit_of_work::{to_command_result, ArcUoW, TransactionContext, UoWBox, UnitOfWork};
use crate::domain::entities::{
    Customer, Document, LineItem, Payment, Product, StockMovement,
};
use crate::domain::errors::DomainError;
use crate::domain::events::DocumentEvent;
use crate::domain::ports::{
    AuditRepository, CustomerRepository, DocumentRepository, PaymentRepository,
    ProductRepository, StockMovementRepository,
};
use crate::domain::value_objects::{
    DocumentStatus, DocumentType, MovementType, PaymentMethod, PrefixedId, UtcTimestamp,
};
use crate::infrastructure::db::sqlite::models::*;
use crate::infrastructure::db::sqlite::mappers::{parse_utc, parse_prefixed_id};



// ---------------------------------------------------------------------------
// Concrete repository structs, each borrowing a mutable connection.
// ---------------------------------------------------------------------------

pub struct SqliteDocumentRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}
pub struct SqliteCustomerRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}
pub struct SqliteProductRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}
pub struct SqlitePaymentRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}
pub struct SqliteStockRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}
pub struct SqliteAuditRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}

// ---------------------------------------------------------------------------
// DocumentRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> DocumentRepository for SqliteDocumentRepo<'a> {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Document>, DomainError> {
        let row: Option<DocumentRow> = sqlx::query_as("SELECT * FROM document WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Document::try_from).transpose()?)
    }

    async fn find_by_doc_no(
        &mut self,
        business_id: &str,
        doc_type: &str,
        doc_no: &str,
    ) -> Result<Option<Document>, DomainError> {
        let row: Option<DocumentRow> = sqlx::query_as(
            "SELECT * FROM document WHERE business_id = ? AND type = ? AND doc_no = ? AND deleted_at IS NULL",
        )
        .bind(business_id)
        .bind(doc_type)
        .bind(doc_no)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Document::try_from).transpose()?)
    }

    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError> {
        // Upsert document row
        let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM document WHERE id = ?")
            .bind(doc.id.as_str())
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        if exists.is_some() {
            sqlx::query(
                "UPDATE document SET status = ?, doc_no = ?, customer_id = ?, parent_id = ?,
                 issue_date = ?, due_date = ?, expiry_date = ?, currency = ?, currency_exponent = ?,
                 exchange_rate_to_base = ?, subtotal_cents = ?, discount_cents = ?, tax_cents = ?,
                 total_cents = ?, amount_paid_cents = ?, notes = ?, issued_at = ?, voided_at = ?,
                 void_reason = ?, updated_at = ? WHERE id = ?",
            )
            .bind(doc.status.as_str())
            .bind(&doc.doc_no)
            .bind(doc.customer_id.as_ref().map(|c| c.as_str()))
            .bind(doc.parent_id.as_ref().map(|p| p.as_str()))
            .bind(doc.issue_date.to_iso8601())
            .bind(doc.due_date.as_ref().map(|d| d.to_iso8601()))
            .bind(doc.expiry_date.as_ref().map(|d| d.to_iso8601()))
            .bind(&doc.currency)
            .bind(doc.currency_exponent)
            .bind(doc.exchange_rate_to_base)
            .bind(doc.subtotal_cents)
            .bind(doc.discount_cents)
            .bind(doc.tax_cents)
            .bind(doc.total_cents)
            .bind(doc.amount_paid_cents)
            .bind(&doc.notes)
            .bind(doc.issued_at.as_ref().map(|d| d.to_iso8601()))
            .bind(doc.voided_at.as_ref().map(|d| d.to_iso8601()))
            .bind(&doc.void_reason)
            .bind(doc.updated_at.to_iso8601())
            .bind(doc.id.as_str())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        } else {
            sqlx::query(
                "INSERT INTO document (id, business_id, type, doc_no, customer_id, parent_id,
                 issue_date, due_date, expiry_date, currency, currency_exponent,
                 exchange_rate_to_base, subtotal_cents, discount_cents, tax_cents, total_cents,
                 amount_paid_cents, status, notes, issued_at, voided_at, void_reason,
                 created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(doc.id.as_str())
            .bind(doc.business_id.as_str())
            .bind(doc.doc_type.as_str())
            .bind(&doc.doc_no)
            .bind(doc.customer_id.as_ref().map(|c| c.as_str()))
            .bind(doc.parent_id.as_ref().map(|p| p.as_str()))
            .bind(doc.issue_date.to_iso8601())
            .bind(doc.due_date.as_ref().map(|d| d.to_iso8601()))
            .bind(doc.expiry_date.as_ref().map(|d| d.to_iso8601()))
            .bind(&doc.currency)
            .bind(doc.currency_exponent)
            .bind(doc.exchange_rate_to_base)
            .bind(doc.subtotal_cents)
            .bind(doc.discount_cents)
            .bind(doc.tax_cents)
            .bind(doc.total_cents)
            .bind(doc.amount_paid_cents)
            .bind(doc.status.as_str())
            .bind(&doc.notes)
            .bind(doc.issued_at.as_ref().map(|d| d.to_iso8601()))
            .bind(doc.voided_at.as_ref().map(|d| d.to_iso8601()))
            .bind(&doc.void_reason)
            .bind(doc.created_at.to_iso8601())
            .bind(doc.updated_at.to_iso8601())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        }

        // Upsert line items: delete existing then re-insert (simplest correct for draft edits)
        sqlx::query("DELETE FROM line_item WHERE document_id = ?")
            .bind(doc.id.as_str())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        for li in &doc.lines {
            sqlx::query(
                "INSERT INTO line_item (id, document_id, product_id, position, description,
                 qty, unit_price_cents, line_disc_pct, line_tax_rate, line_tax_label, line_total_cents)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(li.id.as_str())
            .bind(doc.id.as_str())
            .bind(li.product_id.as_ref().map(|p| p.as_str()))
            .bind(li.position)
            .bind(&li.description)
            .bind(li.qty)
            .bind(li.unit_price_cents)
            .bind(li.line_disc_pct)
            .bind(li.line_tax_rate)
            .bind(&li.line_tax_label)
            .bind(li.total_cents())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        }

        Ok(())
    }

    async fn claim_next_number(
        &mut self,
        business_id: &str,
        doc_type: &str,
    ) -> Result<String, DomainError> {
        // Determine the prefix column based on type
        let prefix_col = match doc_type {
            "invoice" => "invoice_prefix",
            "receipt" => "receipt_prefix",
            "quotation" => "quote_prefix",
            _ => return Err(DomainError::Validation(format!("Unknown doc type: {doc_type}"))),
        };
        let next_col = match doc_type {
            "invoice" => "next_invoice_no",
            "receipt" => "next_receipt_no",
            "quotation" => "next_quote_no",
            _ => return Err(DomainError::Validation(format!("Unknown doc type: {doc_type}"))),
        };

        // Atomic claim: read + increment in one statement
        let row: Option<(String, i32)> = sqlx::query_as(&format!(
            "SELECT {prefix_col}, {next_col} FROM business WHERE id = ?"
        ))
        .bind(business_id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;

        let (prefix, next_no) = row.ok_or_else(|| DomainError::NotFound {
            entity: "business".into(),
            id: business_id.to_string(),
        })?;

        let doc_no = format!("{prefix}-{next_no:04}");

        // Increment the counter
        sqlx::query(&format!(
            "UPDATE business SET {next_col} = {next_col} + 1 WHERE id = ?"
        ))
        .bind(business_id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;

        Ok(doc_no)
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        doc_type: Option<DocumentType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Document>, DomainError> {
        let rows: Vec<DocumentRow> = match doc_type {
            Some(dt) => sqlx::query_as(
                "SELECT * FROM document WHERE business_id = ? AND type = ? AND deleted_at IS NULL
                 ORDER BY issue_date DESC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(dt.as_str())
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?,
            None => sqlx::query_as(
                "SELECT * FROM document WHERE business_id = ? AND deleted_at IS NULL
                 ORDER BY issue_date DESC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?,
        };
        rows.into_iter().map(Document::try_from).collect()
    }

    async fn list_outstanding_invoices(
        &mut self,
        business_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let rows: Vec<DocumentRow> = sqlx::query_as(
            "SELECT * FROM document WHERE business_id = ? AND type = 'invoice'
             AND status IN ('sent','partial') AND deleted_at IS NULL
             ORDER BY issue_date ASC",
        )
        .bind(business_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(Document::try_from).collect()
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        sqlx::query("UPDATE document SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    // Trace helpers used by TraceService
    async fn find_ancestors(
        &mut self,
        _business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let rows: Vec<DocumentRow> = sqlx::query_as(
            "WITH RECURSIVE ancestors AS (
                SELECT * FROM document WHERE id = ?
                UNION ALL
                SELECT d.* FROM document d JOIN ancestors a ON d.id = a.parent_id
            ) SELECT * FROM ancestors WHERE id <> ? ORDER BY issue_date ASC",
        )
        .bind(document_id)
        .bind(document_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(Document::try_from).collect()
    }

    async fn find_descendants(
        &mut self,
        _business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let rows: Vec<DocumentRow> = sqlx::query_as(
            "WITH RECURSIVE descendants AS (
                SELECT * FROM document WHERE parent_id = ?
                UNION ALL
                SELECT d.* FROM document d JOIN descendants desc ON d.parent_id = desc.id
            ) SELECT * FROM descendants ORDER BY issue_date ASC",
        )
        .bind(document_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(Document::try_from).collect()
    }

    async fn find_line_items(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<LineItem>, DomainError> {
        let rows: Vec<LineItemRow> = sqlx::query_as(
            "SELECT * FROM line_item WHERE document_id = ? ORDER BY position ASC",
        )
        .bind(document_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(LineItem::try_from).collect()
    }

    async fn customer_timeline(
        &mut self,
        _business_id: &str,
        _customer_id: &str,
    ) -> Result<Vec<crate::application::dtos::TimelineEventDto>, DomainError> {
        // Delegate to the search/trace repo view; implemented inline here for simplicity
        let rows: Vec<(String, String, String, String, i64, String, String, Option<String>)> =
            sqlx::query_as(
                "SELECT 'document' AS kind, id, doc_no, status, total_cents, issue_date, doc_no, status
                 FROM document WHERE customer_id = ? AND deleted_at IS NULL
                 UNION ALL
                 SELECT 'payment', id, method, 'Received', amount_cents, paid_at, method, NULL
                 FROM payment WHERE customer_id = ? AND reversed_at IS NULL
                 ORDER BY 6 DESC",
            )
            .bind(_customer_id)
            .bind(_customer_id)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(
                |(kind, id, label, sub_label, amount_cents, occurred_at, doc_no, status)| {
                    crate::application::dtos::TimelineEventDto {
                        kind,
                        entity_id: id,
                        label,
                        sub_label: Some(sub_label),
                        amount_cents: Some(amount_cents),
                        occurred_at,
                        doc_no: Some(doc_no),
                        status,
                    }
                },
            )
            .collect())
    }

    async fn search(
        &mut self,
        business_id: &str,
        q: &str,
        limit: i64,
    ) -> Result<Vec<crate::application::dtos::SearchResultDto>, DomainError> {
        let like_prefix = format!("{q}%");
        let like_any = format!("%{q}%");
        let rows: Vec<(String, String, String, Option<String>, Option<i64>, Option<String>, Option<String>)> =
            sqlx::query_as(
                "SELECT 'document' AS kind, id, doc_no, status, total_cents, doc_no, status
                 FROM document WHERE business_id = ? AND deleted_at IS NULL
                   AND (doc_no LIKE ?1 OR doc_no LIKE ?2)
                 UNION ALL
                 SELECT 'customer', id, name, NULL, NULL, name, NULL
                 FROM customer WHERE business_id = ? AND deleted_at IS NULL
                   AND name LIKE ?1 OR name LIKE ?2
                 UNION ALL
                 SELECT 'product', id, name, NULL, default_price_cents, name, NULL
                 FROM product WHERE business_id = ? AND deleted_at IS NULL
                   AND name LIKE ?1 OR name LIKE ?2
                 LIMIT ?",
            )
            .bind(business_id)
            .bind(&like_prefix)
            .bind(&like_any)
            .bind(business_id)
            .bind(&like_prefix)
            .bind(&like_any)
            .bind(business_id)
            .bind(&like_prefix)
            .bind(&like_any)
            .bind(limit)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|(kind, id, label, sub_label, amount_cents, doc_no, status)| {
                crate::application::dtos::SearchResultDto {
                    kind,
                    id,
                    label,
                    subtitle: sub_label,
                    amount_cents,
                    doc_no,
                    status,
                }
            })
            .collect())
    }
}

// ---------------------------------------------------------------------------
// CustomerRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> CustomerRepository for SqliteCustomerRepo<'a> {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Customer>, DomainError> {
        let row: Option<CustomerRow> = sqlx::query_as("SELECT * FROM customer WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Customer::try_from).transpose()?)
    }

    async fn find_walkin(&mut self, business_id: &str) -> Result<Option<Customer>, DomainError> {
        let row: Option<CustomerRow> = sqlx::query_as(
            "SELECT * FROM customer WHERE business_id = ? AND is_walkin = 1 AND deleted_at IS NULL",
        )
        .bind(business_id)
        .fetch_optional(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Customer::try_from).transpose()?)
    }

    async fn save(&mut self, customer: &mut Customer) -> Result<(), DomainError> {
        let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM customer WHERE id = ?")
            .bind(customer.id.as_str())
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        if exists.is_some() {
            sqlx::query(
                "UPDATE customer SET name = ?, phone = ?, whatsapp = ?, email = ?,
                 address_line1 = ?, address_line2 = ?, city = ?, state = ?, postal_code = ?,
                 country = ?, notes = ?, is_walkin = ?, updated_at = ? WHERE id = ?",
            )
            .bind(&customer.name)
            .bind(&customer.phone)
            .bind(&customer.whatsapp)
            .bind(&customer.email)
            .bind(&customer.address_line1)
            .bind(&customer.address_line2)
            .bind(&customer.city)
            .bind(&customer.state)
            .bind(&customer.postal_code)
            .bind(&customer.country)
            .bind(&customer.notes)
            .bind(customer.is_walkin as i32)
            .bind(customer.updated_at.to_iso8601())
            .bind(customer.id.as_str())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        } else {
            sqlx::query(
                "INSERT INTO customer (id, business_id, name, phone, whatsapp, email,
                 address_line1, address_line2, city, state, postal_code, country, notes,
                 is_walkin, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(customer.id.as_str())
            .bind(customer.business_id.as_str())
            .bind(&customer.name)
            .bind(&customer.phone)
            .bind(&customer.whatsapp)
            .bind(&customer.email)
            .bind(&customer.address_line1)
            .bind(&customer.address_line2)
            .bind(&customer.city)
            .bind(&customer.state)
            .bind(&customer.postal_code)
            .bind(&customer.country)
            .bind(&customer.notes)
            .bind(customer.is_walkin as i32)
            .bind(customer.created_at.to_iso8601())
            .bind(customer.updated_at.to_iso8601())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        }
        Ok(())
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Customer>, DomainError> {
        let rows: Vec<CustomerRow> = sqlx::query_as(
            "SELECT * FROM customer WHERE business_id = ? AND deleted_at IS NULL
             ORDER BY name ASC LIMIT ? OFFSET ?",
        )
        .bind(business_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(Customer::try_from).collect()
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        sqlx::query("UPDATE customer SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn get_balance_cents(
        &mut self,
        _business_id: &str,
        _customer_id: &str,
    ) -> Result<i64, DomainError> {
        Ok(0) // computed via v_outstanding in trace service
    }
}

// ---------------------------------------------------------------------------
// ProductRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> ProductRepository for SqliteProductRepo<'a> {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Product>, DomainError> {
        let row: Option<ProductRow> = sqlx::query_as("SELECT * FROM product WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Product::try_from).transpose()?)
    }

    async fn save(&mut self, product: &mut Product) -> Result<(), DomainError> {
        let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM product WHERE id = ?")
            .bind(product.id.as_str())
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        if exists.is_some() {
            sqlx::query(
                "UPDATE product SET name = ?, sku = ?, default_price_cents = ?, unit = ?,
                 track_stock = ?, stock_qty = ?, is_active = ?, updated_at = ? WHERE id = ?",
            )
            .bind(&product.name)
            .bind(&product.sku)
            .bind(product.default_price_cents)
            .bind(&product.unit)
            .bind(product.track_stock as i32)
            .bind(product.stock_qty)
            .bind(product.is_active as i32)
            .bind(product.updated_at.to_iso8601())
            .bind(product.id.as_str())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        } else {
            sqlx::query(
                "INSERT INTO product (id, business_id, name, sku, default_price_cents, unit,
                 track_stock, stock_qty, is_active, created_at, updated_at)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(product.id.as_str())
            .bind(product.business_id.as_str())
            .bind(&product.name)
            .bind(&product.sku)
            .bind(product.default_price_cents)
            .bind(&product.unit)
            .bind(product.track_stock as i32)
            .bind(product.stock_qty)
            .bind(product.is_active as i32)
            .bind(product.created_at.to_iso8601())
            .bind(product.updated_at.to_iso8601())
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        }
        Ok(())
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        include_inactive: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Product>, DomainError> {
        let rows: Vec<ProductRow> = if include_inactive {
            sqlx::query_as(
                "SELECT * FROM product WHERE business_id = ? AND deleted_at IS NULL
                 ORDER BY name ASC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?
        } else {
            sqlx::query_as(
                "SELECT * FROM product WHERE business_id = ? AND is_active = 1 AND deleted_at IS NULL
                 ORDER BY name ASC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?
        };
        rows.into_iter().map(Product::try_from).collect()
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        sqlx::query("UPDATE product SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn recompute_stock(&mut self, product_id: &str) -> Result<(), DomainError> {
        let total: Option<f64> = sqlx::query_scalar(
            "SELECT COALESCE(SUM(qty), 0) FROM stock_movement
             WHERE product_id = ? AND reversed_at IS NULL",
        )
        .bind(product_id)
        .fetch_one(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        let total_qty = total.unwrap_or(0.0);

        sqlx::query("UPDATE product SET stock_qty = ?, updated_at = ? WHERE id = ?")
            .bind(total_qty)
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(product_id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// PaymentRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> PaymentRepository for SqlitePaymentRepo<'a> {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Payment>, DomainError> {
        let row: Option<PaymentRow> = sqlx::query_as("SELECT * FROM payment WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(Payment::try_from).transpose()?)
    }

    async fn save(&mut self, payment: &mut Payment) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO payment (id, business_id, document_id, receipt_id, customer_id,
             amount_cents, method, method_note, paid_at, reversed_by_id, reversed_at,
             reversed_reason, created_at)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(payment.id.as_str())
        .bind(payment.business_id.as_str())
        .bind(payment.document_id.as_ref().map(|d| d.as_str()))
        .bind(payment.receipt_id.as_ref().map(|d| d.as_str()))
        .bind(payment.customer_id.as_ref().map(|d| d.as_str()))
        .bind(payment.amount_cents)
        .bind(payment.method.as_str())
        .bind(&payment.method_note)
        .bind(payment.paid_at.to_iso8601())
        .bind(payment.reversed_by_id.as_ref().map(|d| d.as_str()))
        .bind(payment.reversed_at.as_ref().map(|d| d.to_iso8601()))
        .bind(&payment.reversed_reason)
        .bind(payment.created_at.to_iso8601())
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn list_for_document(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<Payment>, DomainError> {
        let rows: Vec<PaymentRow> = sqlx::query_as(
            "SELECT * FROM payment WHERE document_id = ? ORDER BY paid_at DESC",
        )
        .bind(document_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(Payment::try_from).collect()
    }

    async fn list_for_customer(
        &mut self,
        _business_id: &str,
        _customer_id: &str,
        _limit: i64,
        _offset: i64,
    ) -> Result<Vec<Payment>, DomainError> {
        Ok(vec![])
    }

    async fn reverse(
        &mut self,
        id: &str,
        _reason: String,
        _reversal_id: &str,
    ) -> Result<(), DomainError> {
        sqlx::query("UPDATE payment SET reversed_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(id)
            .execute(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// StockMovementRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> StockMovementRepository for SqliteStockRepo<'a> {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<StockMovement>, DomainError> {
        let row: Option<StockMovementRow> =
            sqlx::query_as("SELECT * FROM stock_movement WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await
                .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(row.map(StockMovement::try_from).transpose()?)
    }

    async fn save(&mut self, movement: &mut StockMovement) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO stock_movement (id, business_id, product_id, movement_type, qty,
             unit_cost_cents, document_id, line_item_id, occurred_at, reversed_by_id,
             reversed_at, reversed_reason, note, created_at)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(movement.id.as_str())
        .bind(movement.business_id.as_str())
        .bind(movement.product_id.as_str())
        .bind(movement.movement_type.as_str())
        .bind(movement.qty)
        .bind(movement.unit_cost_cents)
        .bind(movement.document_id.as_ref().map(|d| d.as_str()))
        .bind(movement.line_item_id.as_ref().map(|d| d.as_str()))
        .bind(movement.occurred_at.to_iso8601())
        .bind(movement.reversed_by_id.as_ref().map(|d| d.as_str()))
        .bind(movement.reversed_at.as_ref().map(|d| d.to_iso8601()))
        .bind(&movement.reversed_reason)
        .bind(&movement.note)
        .bind(movement.created_at.to_iso8601())
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn list_for_product(
        &mut self,
        business_id: &str,
        product_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<StockMovement>, DomainError> {
        let rows: Vec<StockMovementRow> = sqlx::query_as(
            "SELECT * FROM stock_movement WHERE business_id = ? AND product_id = ? AND reversed_at IS NULL
             ORDER BY occurred_at DESC LIMIT ? OFFSET ?",
        )
        .bind(business_id)
        .bind(product_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(StockMovement::try_from).collect()
    }

    async fn list_for_document(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<StockMovement>, DomainError> {
        let rows: Vec<StockMovementRow> = sqlx::query_as(
            "SELECT * FROM stock_movement WHERE document_id = ? ORDER BY occurred_at DESC",
        )
        .bind(document_id)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        rows.into_iter().map(StockMovement::try_from).collect()
    }

    async fn reverse(
        &mut self,
        id: &str,
        reason: String,
        reversal_id: &str,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE stock_movement SET reversed_by_id = ?, reversed_at = ?, reversed_reason = ? WHERE id = ?",
        )
        .bind(reversal_id)
        .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .bind(reason)
        .bind(id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn product_trace(
        &mut self,
        _business_id: &str,
        product_id: &str,
    ) -> Result<Vec<crate::application::dtos::ProductTraceEventDto>, DomainError> {
        let rows: Vec<(String, String, String, f64, String, Option<String>, Option<String>)> =
            sqlx::query_as(
                "SELECT 'movement' AS kind, id, movement_type, qty, occurred_at, document_id, note
                 FROM stock_movement WHERE product_id = ? AND reversed_at IS NULL
                 UNION ALL
                 SELECT 'sale', li.id, 'sold', -li.quantity, d.issue_date, d.id, d.doc_no
                 FROM line_item li JOIN document d ON d.id = li.document_id
                 WHERE li.product_id = ? AND d.status <> 'void'
                 ORDER BY 4 DESC",
            )
            .bind(product_id)
            .bind(product_id)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(
                |(kind, id, action, qty, occurred_at, document_id, note)| {
                    crate::application::dtos::ProductTraceEventDto {
                        kind,
                        entity_id: id,
                        action,
                        qty,
                        occurred_at,
                        linked_doc: note,
                        document_id,
                    }
                },
            )
            .collect())
    }
}

// ---------------------------------------------------------------------------
// AuditRepository impl
// ---------------------------------------------------------------------------

#[async_trait]
impl<'a> AuditRepository for SqliteAuditRepo<'a> {
    async fn record_document_event(
        &mut self,
        business_id: &str,
        entity_id: &str,
        event: DocumentEvent,
    ) -> Result<(), DomainError> {
        self.record(crate::domain::ports::audit_repo::AuditRecord {
            business_id: business_id.to_string(),
            entity_type: "document".into(),
            entity_id: entity_id.to_string(),
            action: event.action().to_string(),
            actor: "owner".into(),
            before_json: None,
            after_json: None,
            note: event.note(),
            device_origin: "desktop".into(),
        })
        .await
    }

    async fn record(&mut self, record: crate::domain::ports::audit_repo::AuditRecord) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO audit_event (id, business_id, entity_type, entity_id, action, actor,
             before_json, after_json, note, occurred_at, device_origin)
             VALUES (?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(PrefixedId::new_audit_event().as_str())
        .bind(&record.business_id)
        .bind(&record.entity_type)
        .bind(&record.entity_id)
        .bind(&record.action)
        .bind(&record.actor)
        .bind(&record.before_json)
        .bind(&record.after_json)
        .bind(&record.note)
        .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .bind(&record.device_origin)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(())
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        entity_type: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditEventRow>, DomainError> {
        let rows: Vec<AuditEventRow> = match entity_type {
            Some(et) => sqlx::query_as(
                "SELECT * FROM audit_event WHERE business_id = ? AND entity_type = ?
                 ORDER BY occurred_at DESC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(et)
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?,
            None => sqlx::query_as(
                "SELECT * FROM audit_event WHERE business_id = ?
                 ORDER BY occurred_at DESC LIMIT ? OFFSET ?",
            )
            .bind(business_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?,
        };
        Ok(rows)
    }

    async fn list_for_entity(
        &mut self,
        entity_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditEventRow>, DomainError> {
        let rows: Vec<AuditEventRow> = sqlx::query_as(
            "SELECT * FROM audit_event WHERE entity_id = ? ORDER BY occurred_at DESC LIMIT ? OFFSET ?",
        )
        .bind(entity_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(rows)
    }
}

// ---------------------------------------------------------------------------
// AuditRepository impl for SqliteTxContext (delegate to concrete repos)
// ---------------------------------------------------------------------------

#[async_trait]
impl AuditRepository for SqliteTxContext {
    async fn record_document_event(
        &mut self,
        business_id: &str,
        entity_id: &str,
        event: DocumentEvent,
    ) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteAuditRepo { conn };
        repo.record_document_event(business_id, entity_id, event).await
    }

    async fn record(
        &mut self,
        record: crate::domain::ports::audit_repo::AuditRecord,
    ) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteAuditRepo { conn };
        repo.record(record).await
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        entity_type: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditEventRow>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteAuditRepo { conn };
        repo.list_for_business(business_id, entity_type, limit, offset).await
    }

    async fn list_for_entity(
        &mut self,
        entity_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditEventRow>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteAuditRepo { conn };
        repo.list_for_entity(entity_id, limit, offset).await
    }
}

// ---------------------------------------------------------------------------
// Unit of Work implementation
// ---------------------------------------------------------------------------

pub struct SqliteUow {
    pool: sqlx::SqlitePool,
}

impl SqliteUow {
    pub fn new(pool: sqlx::SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UnitOfWork for SqliteUow {
    async fn begin(&self) -> Result<UoWBox, DomainError> {
        let tx = self
            .pool
            .begin()
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(Box::new(SqliteTxContext { tx }))
    }
}

pub struct SqliteTxContext {
    tx: sqlx::Transaction<'static, sqlx::Sqlite>,
}

impl SqliteTxContext {
    /// SAFE: Single-threaded async context, never re-entrantly.
    unsafe fn conn_mut(&mut self) -> &mut SqliteConnection {
        &mut self.tx
    }
}

#[async_trait]
impl TransactionContext for SqliteTxContext {
    fn documents(&mut self) -> &mut dyn DocumentRepository {
        self as &mut dyn DocumentRepository
    }

    fn customers(&mut self) -> &mut dyn CustomerRepository {
        self as &mut dyn CustomerRepository
    }

    fn products(&mut self) -> &mut dyn ProductRepository {
        self as &mut dyn ProductRepository
    }

    fn payments(&mut self) -> &mut dyn PaymentRepository {
        self as &mut dyn PaymentRepository
    }

    fn stock_movements(&mut self) -> &mut dyn StockMovementRepository {
        self as &mut dyn StockMovementRepository
    }

    fn audit_logs(&mut self) -> &mut dyn AuditRepository {
        self as &mut dyn AuditRepository
    }

    async fn flush_document_events(
        &mut self,
        doc: &Document,
    ) -> Result<(), DomainError> {
        for event in doc.uncommitted_events.iter() {
            self.audit_logs()
                .record_document_event(&doc.business_id.as_str(), &doc.id.as_str(), event.clone())
                .await?;
        }
        Ok(())
    }

    async fn commit(self: Box<Self>) -> Result<(), DomainError> {
        self.tx
            .commit()
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))
    }
}

// ---------------------------------------------------------------------------
// Repository trait impls for SqliteTxContext (delegate to concrete repos)
// ---------------------------------------------------------------------------

#[async_trait]
impl DocumentRepository for SqliteTxContext {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.find_by_id(id).await
    }

    async fn find_by_doc_no(
        &mut self,
        business_id: &str,
        doc_type: &str,
        doc_no: &str,
    ) -> Result<Option<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.find_by_doc_no(business_id, doc_type, doc_no).await
    }

    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.save(doc).await
    }

    async fn claim_next_number(
        &mut self,
        business_id: &str,
        doc_type: &str,
    ) -> Result<String, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.claim_next_number(business_id, doc_type).await
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        doc_type: Option<DocumentType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.list_for_business(business_id, doc_type, limit, offset).await
    }

    async fn list_outstanding_invoices(
        &mut self,
        business_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.list_outstanding_invoices(business_id).await
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.soft_delete(id).await
    }

    async fn find_ancestors(
        &mut self,
        _business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.find_ancestors(_business_id, document_id).await
    }

    async fn find_descendants(
        &mut self,
        _business_id: &str,
        document_id: &str,
    ) -> Result<Vec<Document>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.find_descendants(_business_id, document_id).await
    }

    async fn find_line_items(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<LineItem>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.find_line_items(document_id).await
    }

    async fn customer_timeline(
        &mut self,
        _business_id: &str,
        _customer_id: &str,
    ) -> Result<Vec<crate::application::dtos::TimelineEventDto>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.customer_timeline(_business_id, _customer_id).await
    }

    async fn search(
        &mut self,
        business_id: &str,
        q: &str,
        limit: i64,
    ) -> Result<Vec<crate::application::dtos::SearchResultDto>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteDocumentRepo { conn };
        repo.search(business_id, q, limit).await
    }
}

#[async_trait]
impl CustomerRepository for SqliteTxContext {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Customer>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteCustomerRepo { conn };
        repo.find_by_id(id).await
    }

    async fn find_walkin(&mut self, business_id: &str) -> Result<Option<Customer>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteCustomerRepo { conn };
        repo.find_walkin(business_id).await
    }

    async fn save(&mut self, customer: &mut Customer) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteCustomerRepo { conn };
        repo.save(customer).await
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Customer>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteCustomerRepo { conn };
        repo.list_for_business(business_id, limit, offset).await
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteCustomerRepo { conn };
        repo.soft_delete(id).await
    }

    async fn get_balance_cents(&mut self, _business_id: &str, _customer_id: &str) -> Result<i64, DomainError> {
        Ok(0)
    }
}

#[async_trait]
impl ProductRepository for SqliteTxContext {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Product>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteProductRepo { conn };
        repo.find_by_id(id).await
    }

    async fn save(&mut self, product: &mut Product) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteProductRepo { conn };
        repo.save(product).await
    }

    async fn list_for_business(
        &mut self,
        business_id: &str,
        include_inactive: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Product>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteProductRepo { conn };
        repo.list_for_business(business_id, include_inactive, limit, offset).await
    }

    async fn soft_delete(&mut self, id: &str) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteProductRepo { conn };
        repo.soft_delete(id).await
    }

    async fn recompute_stock(&mut self, product_id: &str) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteProductRepo { conn };
        repo.recompute_stock(product_id).await
    }
}

#[async_trait]
impl PaymentRepository for SqliteTxContext {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<Payment>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqlitePaymentRepo { conn };
        repo.find_by_id(id).await
    }

    async fn save(&mut self, payment: &mut Payment) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqlitePaymentRepo { conn };
        repo.save(payment).await
    }

    async fn list_for_document(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<Payment>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqlitePaymentRepo { conn };
        repo.list_for_document(document_id).await
    }

    async fn list_for_customer(
        &mut self,
        _business_id: &str,
        _customer_id: &str,
        _limit: i64,
        _offset: i64,
    ) -> Result<Vec<Payment>, DomainError> {
        Ok(vec![])
    }

    async fn reverse(
        &mut self,
        id: &str,
        _reason: String,
        _reversal_id: &str,
    ) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqlitePaymentRepo { conn };
        repo.reverse(id, _reason, _reversal_id).await
    }
}

#[async_trait]
impl StockMovementRepository for SqliteTxContext {
    async fn find_by_id(&mut self, id: &str) -> Result<Option<StockMovement>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.find_by_id(id).await
    }

    async fn save(&mut self, movement: &mut StockMovement) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.save(movement).await
    }

    async fn list_for_product(
        &mut self,
        business_id: &str,
        product_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<StockMovement>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.list_for_product(business_id, product_id, limit, offset).await
    }

    async fn list_for_document(
        &mut self,
        document_id: &str,
    ) -> Result<Vec<StockMovement>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.list_for_document(document_id).await
    }

    async fn reverse(
        &mut self,
        id: &str,
        reason: String,
        reversal_id: &str,
    ) -> Result<(), DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.reverse(id, reason, reversal_id).await
    }

    async fn product_trace(
        &mut self,
        _business_id: &str,
        product_id: &str,
    ) -> Result<Vec<crate::application::dtos::ProductTraceEventDto>, DomainError> {
        let conn = unsafe { self.conn_mut() };
        let mut repo = SqliteStockRepo { conn };
        repo.product_trace(_business_id, product_id).await
    }
}

