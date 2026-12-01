// Auto-generated TypeScript types mirroring Rust DTOs (src-tauri/src/application/dtos.rs)
// These must stay in sync with the Rust side.

export type CommandResult<T> = {
  ok: boolean;
  data: T | null;
  error: string | null;
};

export interface DocumentDto {
  id: string;
  doc_no: string | null;
  doc_type: string;
  status: string;
  customer_id: string | null;
  customer_name: string | null;
  parent_id: string | null;
  issue_date: string;
  due_date: string | null;
  expiry_date: string | null;
  currency: string;
  currency_exponent: number;
  subtotal_cents: number;
  discount_cents: number;
  tax_cents: number;
  total_cents: number;
  amount_paid_cents: number;
  outstanding_cents: number;
  notes: string | null;
  issued_at: string | null;
  voided_at: string | null;
  void_reason: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface LineItemDto {
  id: string;
  document_id: string;
  product_id: string | null;
  product_name: string | null;
  position: number;
  description: string;
  qty: number;
  unit_price_cents: number;
  line_disc_pct: number;
  line_tax_rate: number;
  line_tax_label: string | null;
  subtotal_cents: number;
  discount_cents: number;
  tax_cents: number;
  total_cents: number;
}

export interface CustomerDto {
  id: string;
  name: string;
  phone: string | null;
  whatsapp: string | null;
  email: string | null;
  is_walkin: boolean;
  balance_cents: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface ProductDto {
  id: string;
  name: string;
  sku: string | null;
  default_price_cents: number;
  unit: string;
  track_stock: boolean;
  stock_qty: number;
  is_active: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface PaymentDto {
  id: string;
  document_id: string | null;
  receipt_id: string | null;
  customer_id: string | null;
  amount_cents: number;
  method: string;
  method_note: string | null;
  paid_at: string;
  reversed_at: string | null;
  created_at: string;
}

export interface StockMovementDto {
  id: string;
  product_id: string;
  product_name: string | null;
  movement_type: string;
  qty: number;
  document_id: string | null;
  occurred_at: string;
  reversed_at: string | null;
  note: string | null;
}

export interface AuditEventDto {
  id: string;
  entity_type: string;
  entity_id: string;
  action: string;
  actor: string;
  before_json: string | null;
  after_json: string | null;
  note: string | null;
  occurred_at: string;
  device_origin: string;
}

export interface DocumentTraceDto {
  document: DocumentDto;
  ancestors: DocumentDto[];
  descendants: DocumentDto[];
  line_items: LineItemDto[];
  stock_movements: StockMovementDto[];
  payments: PaymentDto[];
  audit_events: AuditEventDto[];
}

export interface SearchResultDto {
  kind: string; // document | customer | product | payment
  id: string;
  label: string;
  subtitle: string | null;
  amount_cents: number | null;
  doc_no: string | null;
  status: string | null;
}

export interface TimelineEventDto {
  kind: string; // document | payment
  entity_id: string;
  label: string;
  sub_label: string | null;
  amount_cents: number | null;
  occurred_at: string;
  doc_no: string | null;
  status: string | null;
}

export interface ProductTraceEventDto {
  kind: string; // movement | sale
  entity_id: string;
  action: string;
  qty: number;
  occurred_at: string;
  linked_doc: string | null;
  document_id: string | null;
}

export interface BusinessDto {
  id: string;
  name: string;
  currency: string;
  currency_exponent: number;
  locale: string;
  timezone: string;
  invoice_prefix: string;
  receipt_prefix: string;
  quote_prefix: string;
  next_invoice_no: number;
  next_receipt_no: number;
  next_quote_no: number;
}

// Command input types (mirror src-tauri/src/application/commands.rs)

export interface CreateDocumentCommand {
  customer_id: string | null;
  doc_type: string; // quotation | invoice | receipt
  issue_date: string;
  due_date: string | null;
  expiry_date: string | null;
  currency: string;
  notes: string | null;
  line_items: CreateLineItemCommand[];
}

export interface CreateLineItemCommand {
  product_id: string | null;
  description: string;
  qty: number;
  unit_price_cents: number;
  line_disc_pct: number;
  line_tax_rate: number;
  line_tax_label: string | null;
}

export interface IssueDocumentCommand {
  document_id: string;
}

export interface UpdateDocumentCommand {
  document_id: string;
  customer_id: string | null;
  due_date: string | null;
  expiry_date: string | null;
  notes: string | null;
}

export interface VoidDocumentCommand {
  document_id: string;
  reason: string;
}

export interface PostPaymentCommand {
  invoice_id: string;
  amount_cents: number;
  method: string;
  method_note: string | null;
  paid_at: string | null;
  customer_id: string | null;
}

export interface CreateCustomerCommand {
  name: string;
  phone: string | null;
  whatsapp: string | null;
  email: string | null;
  address_line1: string | null;
  address_line2: string | null;
  city: string | null;
  state: string | null;
  postal_code: string | null;
  country: string | null;
  notes: string | null;
  is_walkin: boolean;
}

export interface UpdateCustomerCommand {
  customer_id: string;
  name: string;
  phone: string | null;
  whatsapp: string | null;
  email: string | null;
  address_line1: string | null;
  address_line2: string | null;
  city: string | null;
  state: string | null;
  postal_code: string | null;
  country: string | null;
  notes: string | null;
}

export interface CreateProductCommand {
  name: string;
  sku: string | null;
  default_price_cents: number;
  unit: string;
  track_stock: boolean;
}

export interface UpdateProductCommand {
  product_id: string;
  name: string;
  sku: string | null;
  default_price_cents: number;
  unit: string;
  track_stock: boolean;
}

export interface ReversePaymentCommand {
  payment_id: string;
  reason: string;
}

export interface ReverseStockMovementCommand {
  movement_id: string;
  reason: string;
}

export interface RecordStockMovementCommand {
  product_id: string;
  movement_type: string;
  qty: number;
  document_id: string | null;
  line_item_id: string | null;
  occurred_at: string | null;
  note: string | null;
}

export interface SearchCommand {
  q: string;
  limit: number | null;
}

export interface CreateBackupCommand {
  passphrase: string;
  destination: string;
}

export interface RestoreBackupCommand {
  archive_path: string;
  passphrase: string;
}

export interface UpdateBusinessCommand {
  name: string | null;
  currency: string | null;
  locale: string | null;
  timezone: string | null;
  invoice_prefix: string | null;
  receipt_prefix: string | null;
  quote_prefix: string | null;
}

export interface SetupBusinessCommand {
  name: string;
  legal_name: string | null;
  currency: string;
  locale: string;
  timezone: string;
  address_line1: string | null;
  address_line2: string | null;
  city: string | null;
  state: string | null;
  postal_code: string | null;
  country: string | null;
  phone: string | null;
  email: string | null;
  website: string | null;
  invoice_prefix: string | null;
  receipt_prefix: string | null;
  quote_prefix: string | null;
  seed_demo: boolean;
}

export interface CreateBusinessCommand {
  name: string;
  currency: string;
  locale: string;
}
