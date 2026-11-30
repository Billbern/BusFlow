import { describe, it, expect } from 'vitest';
import { formatMoney, formatDate, formatStatus, formatDocType, formatMovementType, formatPaymentMethod } from './index';

describe('formatMoney', () => {
  it('formats USD cents correctly', () => {
    expect(formatMoney(1000, 'USD', 2)).toBe('$10.00');
  });

  it('formats zero cents', () => {
    expect(formatMoney(0, 'USD', 2)).toBe('$0.00');
  });

  it('formats negative amounts', () => {
    expect(formatMoney(-500, 'USD', 2)).toBe('-$5.00');
  });

  it('formats GHS (Ghana Cedi)', () => {
    const result = formatMoney(2500, 'GHS', 2);
    expect(result).toContain('25.00');
    expect(result).toContain('GHS');
  });

  it('formats with exponent 0 (JPY)', () => {
    expect(formatMoney(1000, 'JPY', 0)).toBe('¥1,000');
  });

  it('handles large amounts', () => {
    expect(formatMoney(1234567, 'USD', 2)).toBe('$12,345.67');
  });
});

describe('formatDate', () => {
  it('formats ISO date string', () => {
    expect(formatDate('2024-01-15T10:30:00.000Z')).toContain('2024');
  });
});

describe('formatStatus', () => {
  it('maps draft to Draft', () => {
    expect(formatStatus('draft')).toBe('Draft');
  });

  it('maps paid to Paid', () => {
    expect(formatStatus('paid')).toBe('Paid');
  });

  it('returns unknown status as-is', () => {
    expect(formatStatus('unknown')).toBe('unknown');
  });
});

describe('formatDocType', () => {
  it('maps quotation to Quotation', () => {
    expect(formatDocType('quotation')).toBe('Quotation');
  });

  it('maps invoice to Invoice', () => {
    expect(formatDocType('invoice')).toBe('Invoice');
  });

  it('maps receipt to Receipt', () => {
    expect(formatDocType('receipt')).toBe('Receipt');
  });
});

describe('formatMovementType', () => {
  it('maps in_purchase to In - Purchase', () => {
    expect(formatMovementType('in_purchase')).toBe('In - Purchase');
  });

  it('maps out_sale to Out - Sale', () => {
    expect(formatMovementType('out_sale')).toBe('Out - Sale');
  });
});

describe('formatPaymentMethod', () => {
  it('maps cash to Cash', () => {
    expect(formatPaymentMethod('cash')).toBe('Cash');
  });

  it('maps mobile_money to Mobile Money', () => {
    expect(formatPaymentMethod('mobile_money')).toBe('Mobile Money');
  });
});