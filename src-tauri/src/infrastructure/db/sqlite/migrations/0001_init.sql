-- Migration 0001 — core (business, customer, product)
-- PRAGMAs are set at connection open in infrastructure/db/sqlite/mod.rs.

CREATE TABLE IF NOT EXISTS business (
  id                    TEXT PRIMARY KEY,
  name                  TEXT NOT NULL,
  legal_name            TEXT,
  logo_path             TEXT,
  address_line1         TEXT,
  address_line2         TEXT,
  city                  TEXT,
  state                 TEXT,
  postal_code           TEXT,
  country               TEXT,
  phone                 TEXT,
  email                 TEXT,
  website               TEXT,
  currency              TEXT NOT NULL DEFAULT 'USD',
  currency_exponent     INTEGER NOT NULL DEFAULT 2,
  locale                TEXT NOT NULL DEFAULT 'en-US',
  timezone              TEXT NOT NULL DEFAULT 'UTC',
  tax_presets_json      TEXT NOT NULL DEFAULT '[{"label":"No tax","rate":0}]',
  payment_labels_json   TEXT NOT NULL DEFAULT '{}',
  invoice_prefix        TEXT NOT NULL DEFAULT 'INV',
  receipt_prefix        TEXT NOT NULL DEFAULT 'RCP',
  quote_prefix          TEXT NOT NULL DEFAULT 'QTN',
  next_invoice_no       INTEGER NOT NULL DEFAULT 1,
  next_receipt_no       INTEGER NOT NULL DEFAULT 1,
  next_quote_no         INTEGER NOT NULL DEFAULT 1,
  created_at            TEXT NOT NULL,
  updated_at            TEXT NOT NULL,
  deleted_at            TEXT
);

CREATE TABLE IF NOT EXISTS customer (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  phone         TEXT,
  whatsapp      TEXT,
  email         TEXT,
  address_line1 TEXT,
  address_line2 TEXT,
  city          TEXT,
  state         TEXT,
  postal_code   TEXT,
  country       TEXT,
  notes         TEXT,
  is_walkin     INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  deleted_at    TEXT
);
CREATE INDEX IF NOT EXISTS idx_customer_business
  ON customer(business_id, name) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_walkin_per_business
  ON customer(business_id) WHERE is_walkin = 1;

CREATE TABLE IF NOT EXISTS product (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  sku           TEXT,
  default_price_cents INTEGER NOT NULL DEFAULT 0,
  unit          TEXT NOT NULL DEFAULT 'pcs',
  track_stock   INTEGER NOT NULL DEFAULT 0,
  stock_qty     REAL NOT NULL DEFAULT 0,
  is_active     INTEGER NOT NULL DEFAULT 1,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  deleted_at    TEXT
);
CREATE INDEX IF NOT EXISTS idx_product_business
  ON product(business_id, name) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_product_sku
  ON product(business_id, sku) WHERE sku IS NOT NULL AND deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS app_settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
