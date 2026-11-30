import { invoke } from '@tauri-apps/api/core';

export type CommandResult<T> = {
  ok: boolean;
  data: T | null;
  error: string | null;
};

export async function apiCall<T = unknown>(
  cmd: string,
  args?: Record<string, unknown>
): Promise<CommandResult<T>> {
  try {
    const result = await invoke<CommandResult<T>>(cmd, args);
    return result;
  } catch (e: unknown) {
    const message = e instanceof Error ? e.message : String(e);
    return { ok: false, data: null, error: message };
  }
}

// Document API
export const documentApi = {
  list: (docType?: string) => apiCall('list_documents', { doc_type: docType }),
  listOutstanding: () => apiCall('list_outstanding_invoices'),
  create: (payload: any) => apiCall('create_document', payload),
  addLineItem: (documentId: string, payload: any) =>
    apiCall('add_line_item', { document_id: documentId, ...payload }),
  update: (payload: any) => apiCall('update_document', payload),
  issue: (documentId: string) => apiCall('issue_document', { document_id: documentId }),
  void: (documentId: string, reason: string) =>
    apiCall('void_document', { document_id: documentId, reason }),
  get: (documentId: string) => apiCall('get_document', { document_id: documentId }),
};

// Customer API
export const customerApi = {
  list: () => apiCall('list_customers'),
  create: (payload: any) => apiCall('create_customer', payload),
  update: (payload: any) => apiCall('update_customer', payload),
  delete: (customerId: string) => apiCall('delete_customer', { customer_id: customerId }),
  getWalkin: () => apiCall('get_customer_walkin'),
  balance: (customerId: string) => apiCall('customer_balance', { customer_id: customerId }),
  timeline: (customerId: string) => apiCall('customer_timeline', { customer_id: customerId }),
};

// Product API
export const productApi = {
  list: () => apiCall('list_products'),
  create: (payload: any) => apiCall('create_product', payload),
  update: (payload: any) => apiCall('update_product', payload),
  delete: (productId: string) => apiCall('delete_product', { product_id: productId }),
  recomputeStock: (productId: string) =>
    apiCall('recompute_product_stock', { product_id: productId }),
  trace: (productId: string) => apiCall('product_trace', { product_id: productId }),
};

// Payment API
export const paymentApi = {
  post: (payload: any) => apiCall('post_payment', payload),
  reverse: (paymentId: string, reason: string) =>
    apiCall('reverse_payment', { payment_id: paymentId, reason }),
  listForDocument: (documentId: string) =>
    apiCall('list_payments_for_document', { document_id: documentId }),
};

// Stock API
export const stockApi = {
  listForProduct: (productId: string) =>
    apiCall('list_stock_for_product', { product_id: productId }),
  record: (payload: any) => apiCall('record_stock_movement', payload),
  reverse: (movementId: string, reason: string) =>
    apiCall('reverse_stock_movement', { movement_id: movementId, reason }),
};

// Search API
export const searchApi = {
  search: (q: string, limit?: number) =>
    apiCall('search', { q, limit }),
};

// Trace API
export const traceApi = {
  document: (documentId: string) => apiCall('trace_document', { document_id: documentId }),
};

// PDF API
export const pdfApi = {
  render: (documentId: string) => apiCall('render_document_pdf', { document_id: documentId }),
};

// Backup API
export const backupApi = {
  create: (passphrase: string, destination: string) =>
    apiCall('create_backup', { passphrase, destination }),
  restore: (archivePath: string, passphrase: string) =>
    apiCall('restore_backup', { archive_path: archivePath, passphrase }),
  status: () => apiCall('backup_status'),
};

// Settings API
export const settingsApi = {
  get: () => apiCall('get_settings'),
  set: (key: string, value: string) =>
    apiCall('set_setting', { key, value }),
};

// Business API
export const businessApi = {
  create: (payload: any) => apiCall('create_business', payload),
  get: () => apiCall('get_business'),
  update: (payload: any) => apiCall('update_business', payload),
  setup: (payload: any) => apiCall('setup_complete', payload),
};