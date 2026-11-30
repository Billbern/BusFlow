-- Migration 0004 — read-only views for trace queries

CREATE VIEW IF NOT EXISTS v_outstanding AS
SELECT business_id, customer_id,
       SUM(total_cents - amount_paid_cents) AS owed_cents,
       COUNT(*) AS docs,
       MIN(issue_date) AS oldest_issue_date
FROM document
WHERE type = 'invoice'
  AND status IN ('sent','partial')
  AND deleted_at IS NULL
GROUP BY business_id, customer_id;

CREATE VIEW IF NOT EXISTS v_customer_timeline AS
SELECT business_id, customer_id, occurred_at, 'document' AS kind, id AS ref_id,
       doc_no AS label, type AS subkind, total_cents AS amount_cents
FROM document
WHERE customer_id IS NOT NULL AND deleted_at IS NULL
UNION ALL
SELECT business_id, customer_id, paid_at, 'payment', id, method, 'payment', amount_cents
FROM payment
WHERE customer_id IS NOT NULL AND reversed_at IS NULL;

CREATE VIEW IF NOT EXISTS v_product_trace AS
SELECT business_id, product_id, occurred_at, 'movement' AS kind, id AS ref_id,
       movement_type AS subkind, qty, document_id
FROM stock_movement WHERE reversed_at IS NULL
UNION ALL
SELECT d.business_id, li.product_id, d.issue_date, 'line_item', li.id, d.type, li.qty, d.id
FROM line_item li JOIN document d ON d.id = li.document_id
WHERE li.product_id IS NOT NULL AND d.deleted_at IS NULL;
