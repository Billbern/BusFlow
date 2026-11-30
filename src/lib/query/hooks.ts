import {
  useQuery,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';
import {
  documentApi,
  customerApi,
  productApi,
  paymentApi,
  stockApi,
  searchApi,
  traceApi,
  pdfApi,
  backupApi,
  settingsApi,
  businessApi,
} from '../api/client';

export const queryKeys = {
  documents: ['documents'],
  document: (id: string) => ['document', id],
  outstandingInvoices: ['invoices', 'outstanding'],
  customers: ['customers'],
  customer: (id: string) => ['customer', id],
  customerTimeline: (id: string) => ['customer', id, 'timeline'],
  customerBalance: (id: string) => ['customer', id, 'balance'],
  products: ['products'],
  product: (id: string) => ['product', id],
  productTrace: (id: string) => ['product', id, 'trace'],
  stockForProduct: (id: string) => ['stock', id],
  paymentsForDocument: (id: string) => ['payments', id],
  search: (q: string) => ['search', q],
  traceDocument: (id: string) => ['trace', 'document', id],
  settings: ['settings'],
  business: ['business'],
  pdf: (id: string) => ['pdf', id],
};

// ---------- Document Hooks ----------

export function useDocuments(docType?: string) {
  return useQuery({
    queryKey: [...queryKeys.documents, docType],
    queryFn: () => documentApi.list(docType),
  });
}

export function useOutstandingInvoices() {
  return useQuery({
    queryKey: queryKeys.outstandingInvoices,
    queryFn: () => documentApi.listOutstanding(),
  });
}

export function useDocument(id: string) {
  return useQuery({
    queryKey: queryKeys.document(id),
    queryFn: () => documentApi.get(id),
    enabled: !!id,
  });
}

export function useCreateDocument() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: documentApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
      queryClient.invalidateQueries({ queryKey: queryKeys.outstandingInvoices });
    },
  });
}

export function useIssueDocument() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: documentApi.issue,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
      queryClient.invalidateQueries({ queryKey: queryKeys.outstandingInvoices });
    },
  });
}

export function useVoidDocument() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, reason }: { id: string; reason: string }) =>
      documentApi.void(id, reason),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
      queryClient.invalidateQueries({ queryKey: queryKeys.outstandingInvoices });
    },
  });
}

export function useAddLineItem() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ documentId, payload }: { documentId: string; payload: any }) =>
      documentApi.addLineItem(documentId, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
    },
  });
}

// ---------- Customer Hooks ----------

export function useCustomers() {
  return useQuery({
    queryKey: queryKeys.customers,
    queryFn: () => customerApi.list(),
  });
}

export function useCustomerTimeline(customerId: string) {
  return useQuery({
    queryKey: queryKeys.customerTimeline(customerId),
    queryFn: () => customerApi.timeline(customerId),
    enabled: !!customerId,
  });
}

export function useCustomerBalance(customerId: string) {
  return useQuery({
    queryKey: queryKeys.customerBalance(customerId),
    queryFn: () => customerApi.balance(customerId),
    enabled: !!customerId,
  });
}

export function useCreateCustomer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: customerApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.customers });
    },
  });
}

// ---------- Product Hooks ----------

export function useProducts() {
  return useQuery({
    queryKey: queryKeys.products,
    queryFn: () => productApi.list(),
  });
}

export function useProductTrace(productId: string) {
  return useQuery({
    queryKey: queryKeys.productTrace(productId),
    queryFn: () => productApi.trace(productId),
    enabled: !!productId,
  });
}

export function useCreateProduct() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: productApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.products });
    },
  });
}

// ---------- Payment Hooks ----------

export function usePostPayment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: paymentApi.post,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
      queryClient.invalidateQueries({ queryKey: queryKeys.outstandingInvoices });
    },
  });
}

export function useReversePayment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, reason }: { id: string; reason: string }) =>
      paymentApi.reverse(id, reason),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.documents });
      queryClient.invalidateQueries({ queryKey: queryKeys.outstandingInvoices });
    },
  });
}

// ---------- Search Hook ----------

export function useSearch(q: string, limit?: number) {
  return useQuery({
    queryKey: queryKeys.search(q),
    queryFn: () => searchApi.search(q, limit),
    enabled: q.length > 0,
  });
}

// ---------- Trace Hook ----------

export function useTraceDocument(documentId: string) {
  return useQuery({
    queryKey: queryKeys.traceDocument(documentId),
    queryFn: () => traceApi.document(documentId),
    enabled: !!documentId,
  });
}

// ---------- PDF Hook ----------

export function useRenderPdf(documentId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => pdfApi.render(documentId),
  });
}

// ---------- Backup Hooks ----------

export function useCreateBackup() {
  return useMutation({
    mutationFn: ({ passphrase, destination }: { passphrase: string; destination: string }) =>
      backupApi.create(passphrase, destination),
  });
}

export function useRestoreBackup() {
  return useMutation({
    mutationFn: ({ archivePath, passphrase }: { archivePath: string; passphrase: string }) =>
      backupApi.restore(archivePath, passphrase),
  });
}

// ---------- Settings Hook ----------

export function useSettings() {
  return useQuery({
    queryKey: queryKeys.settings,
    queryFn: () => settingsApi.get(),
  });
}

// ---------- Business Hooks ----------

export function useBusiness() {
  return useQuery({
    queryKey: queryKeys.business,
    queryFn: () => businessApi.get(),
  });
}

export function useSetupBusiness() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: businessApi.setup,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.business });
    },
  });
}