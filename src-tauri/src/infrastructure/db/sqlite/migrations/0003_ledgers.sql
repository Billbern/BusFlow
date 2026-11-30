-- Migration 0003 — ledgers (payments, stock movements, audit, reminders)

CREATE TABLE IF NOT EXISTS payment (
  id                TEXT PRIMARY KEY,
  business_id       TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  document_id       TEXT REFERENCES document(id) ON DELETE SET NULL,
  receipt_id        TEXT REFERENCES document(id) ON DELETE SET NULL,
  customer_id       TEXT REFERENCES customer(id),
  amount_cents      INTEGER NOT NULL,
  method            TEXT NOT NULL CHECK (method IN ('cash','card','bank_transfer','mobile_money','cheque','other')),
  method_note       TEXT,
  paid_at           TEXT NOT NULL,
  reversed_by_id    TEXT REFERENCES payment(id),
  reversed_at       TEXT,
  reversed_reason   TEXT,
  created_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_payment_invoice
  ON payment(document_id) WHERE reversed_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_payment_customer
  ON payment(business_id, customer_id, paid_at DESC);
CREATE INDEX IF NOT EXISTS idx_payment_business ON payment(business_id, paid_at DESC);

CREATE TABLE IF NOT EXISTS stock_movement (
  id                TEXT PRIMARY KEY,
  business_id       TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  product_id        TEXT NOT NULL REFERENCES product(id),
  movement_type     TEXT NOT NULL CHECK (movement_type IN (
    'in_purchase','in_return','in_adjustment','in_transfer',
    'out_sale','out_damage','out_adjustment','out_transfer'
  )),
  qty               REAL NOT NULL,
  unit_cost_cents   INTEGER,
  document_id       TEXT REFERENCES document(id) ON DELETE SET NULL,
  line_item_id      TEXT REFERENCES line_item(id) ON DELETE SET NULL,
  location_id       TEXT,
  occurred_at       TEXT NOT NULL,
  reversed_by_id    TEXT REFERENCES stock_movement(id),
  reversed_at       TEXT,
  reversed_reason   TEXT,
  note              TEXT,
  created_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_stock_product
  ON stock_movement(business_id, product_id, occurred_at DESC) WHERE reversed_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_stock_document
  ON stock_movement(business_id, document_id);

CREATE TABLE IF NOT EXISTS audit_event (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL,
  entity_type   TEXT NOT NULL CHECK (entity_type IN (
    'business','customer','product','document','line_item','payment','stock_movement'
  )),
  entity_id     TEXT NOT NULL,
  action        TEXT NOT NULL CHECK (action IN (
    'create','update','issue','void','delete','restore','reverse','convert','pay'
  )),
  actor         TEXT NOT NULL DEFAULT 'owner',
  before_json   TEXT,
  after_json    TEXT,
  note          TEXT,
  occurred_at   TEXT NOT NULL,
  device_origin TEXT NOT NULL DEFAULT 'desktop'
);
CREATE INDEX IF NOT EXISTS idx_audit_entity
  ON audit_event(business_id, entity_type, entity_id, occurred_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_time
  ON audit_event(business_id, occurred_at DESC);

CREATE TABLE IF NOT EXISTS reminder_log (
  id           TEXT PRIMARY KEY,
  business_id  TEXT NOT NULL,
  customer_id  TEXT NOT NULL,
  document_id  TEXT NOT NULL,
  tone         TEXT,
  message      TEXT,
  sent_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_reminder_customer
  ON reminder_log(business_id, customer_id, sent_at DESC);
