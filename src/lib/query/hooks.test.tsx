import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { renderHook, act, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { ReactNode } from 'react';
import {
  useDocuments,
  useCustomers,
  useProducts,
  useOutstandingInvoices,
} from './hooks';

vi.mock('../api/client', () => ({
  documentApi: {
    list: vi.fn(),
    listOutstanding: vi.fn(),
  },
  customerApi: {
    list: vi.fn(),
  },
  productApi: {
    list: vi.fn(),
  },
}));

import {
  documentApi,
  customerApi,
  productApi,
} from '../api/client';

const createWrapper = () => {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false, staleTime: 0 },
    },
  });
  return ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
  );
};

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('useDocuments', () => {
  it('returns document data from API', async () => {
    const mockDocs = [{ id: 'doc_1', doc_no: 'INV-0001', total_cents: 1000 }];
    vi.mocked(documentApi.list).mockResolvedValue({ ok: true, data: mockDocs, error: null });

    const { result } = renderHook(() => useDocuments(), { wrapper: createWrapper() });

    await waitFor(() => {
      expect(result.current.isSuccess).toBe(true);
    });

    expect(result.current.data?.data).toEqual(mockDocs);
  });
});

describe('useCustomers', () => {
  it('returns customer data from API', async () => {
    const mockCustomers = [{ id: 'cus_1', name: 'John Doe', balance_cents: 5000 }];
    vi.mocked(customerApi.list).mockResolvedValue({ ok: true, data: mockCustomers, error: null });

    const { result } = renderHook(() => useCustomers(), { wrapper: createWrapper() });

    await waitFor(() => {
      expect(result.current.isSuccess).toBe(true);
    });

    expect(result.current.data?.data).toEqual(mockCustomers);
  });
});

describe('useProducts', () => {
  it('returns product data from API', async () => {
    const mockProducts = [{ id: 'prd_1', name: 'Widget', default_price_cents: 999 }];
    vi.mocked(productApi.list).mockResolvedValue({ ok: true, data: mockProducts, error: null });

    const { result } = renderHook(() => useProducts(), { wrapper: createWrapper() });

    await waitFor(() => {
      expect(result.current.isSuccess).toBe(true);
    });

    expect(result.current.data?.data).toEqual(mockProducts);
  });
});

describe('useOutstandingInvoices', () => {
  it('returns outstanding invoices from API', async () => {
    const mockInvoices = [{ id: 'doc_1', doc_no: 'INV-0001', outstanding_cents: 1000 }];
    vi.mocked(documentApi.listOutstanding).mockResolvedValue({
      ok: true,
      data: mockInvoices,
      error: null,
    });

    const { result } = renderHook(() => useOutstandingInvoices(), { wrapper: createWrapper() });

    await waitFor(() => {
      expect(result.current.isSuccess).toBe(true);
    });

    expect(result.current.data?.data).toEqual(mockInvoices);
  });
});
