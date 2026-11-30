-- Migration 0002 — documents and line items

CREATE TABLE IF NOT EXISTS document (
  id                     TEXT PRIMARY KEY,
  business_id            TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  type                   TEXT NOT NULL CHECK (type IN ('quotation','invoice','receipt')),
  doc_no                 TEXT NOT NULL,
  customer_id            TEXT REFERENCES customer(id) ON DELETE SET NULL,
  parent_id              TEXT REFERENCES document(id) ON DELETE SET NULL,
  issue_date             TEXT NOT NULL,
  due_date               TEXT,
  expiry_date            TEXT,
  currency               TEXT NOT NULL,
  currency_exponent      INTEGER NOT NULL DEFAULT 2,
  exchange_rate_to_base  REAL,
  subtotal_cents         INTEGER NOT NULL DEFAULT 0,
  discount_cents         INTEGER NOT NULL DEFAULT 0,
  tax_cents              INTEGER NOT NULL DEFAULT 0,
  total_cents            INTEGER NOT NULL DEFAULT 0,
  amount_paid_cents      INTEGER NOT NULL DEFAULT 0,
  status                 TEXT NOT NULL DEFAULT 'draft'
                       CHECK (status IN ('draft','sent','partial','paid','void',
                                         'accepted','rejected','expired')),
  notes                  TEXT,
  issued_at              TEXT,
  voided_at              TEXT,
  void_reason            TEXT,
  created_at             TEXT NOT NULL,
  updated_at             TEXT NOT NULL,
  deleted_at             TEXT,
  UNIQUE (business_id, type, doc_no)
);
CREATE INDEX IF NOT EXISTS idx_doc_business_type
  ON document(business_id, type, issue_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_doc_customer
  ON document(business_id, customer_id, issue_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_doc_parent ON document(parent_id);
CREATE INDEX IF NOT EXISTS idx_doc_outstanding
  ON document(business_id, status)
  WHERE type = 'invoice' AND status IN ('sent','partial') AND deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS line_item (
  id              TEXT PRIMARY KEY,
  document_id     TEXT NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  product_id      TEXT REFERENCES product(id) ON DELETE SET NULL,
  position        INTEGER NOT NULL,
  description     TEXT NOT NULL,
  qty             REAL NOT NULL DEFAULT 1,
  unit_price_cents INTEGER NOT NULL DEFAULT 0,
  line_disc_pct   REAL NOT NULL DEFAULT 0,
  line_tax_rate   REAL NOT NULL DEFAULT 0,
  line_tax_label  TEXT,
  line_total_cents INTEGER NOT NULL DEFAULT 0,
  UNIQUE (document_id, position)
);
CREATE INDEX IF NOT EXISTS idx_line_document ON line_item(document_id, position);
CREATE INDEX IF NOT EXISTS idx_line_product
  ON line_item(product_id) WHERE product_id IS NOT NULL;
