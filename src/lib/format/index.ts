import { format as dateFnsFormat, formatDistanceToNow, parseISO } from 'date-fns';

/**
 * Format a money amount (cents) for display.
 * Uses Intl.NumberFormat with the given currency and exponent.
 */
export function formatMoney(
  cents: number,
  currency: string = 'USD',
  exponent: number = 2,
  locale: string = 'en-US'
): string {
  const divisor = 10 ** exponent;
  const amount = cents / divisor;
  return new Intl.NumberFormat(locale, {
    style: 'currency',
    currency,
    minimumFractionDigits: exponent,
    maximumFractionDigits: exponent,
  }).format(amount);
}

/**
 * Format a date string for display.
 */
export function formatDate(
  isoString: string,
  locale: string = 'en-US'
): string {
  try {
    const date = parseISO(isoString);
    return dateFnsFormat(date, 'MMM d, yyyy', { locale: undefined as any });
  } catch {
    return isoString;
  }
}

/**
 * Format a date string as relative time (e.g., "2 days ago").
 */
export function formatRelativeDate(
  isoString: string,
  locale: string = 'en-US'
): string {
  try {
    const date = parseISO(isoString);
    return formatDistanceToNow(date, { addSuffix: true, locale: undefined as any });
  } catch {
    return isoString;
  }
}

/**
 * Format a document status for display badge.
 */
export function formatStatus(status: string): string {
  const statusMap: Record<string, string> = {
    draft: 'Draft',
    sent: 'Sent',
    partial: 'Partial',
    paid: 'Paid',
    void: 'Voided',
    accepted: 'Accepted',
    rejected: 'Rejected',
    expired: 'Expired',
  };
  return statusMap[status] || status;
}

/**
 * Format a document type for display.
 */
export function formatDocType(type: string): string {
  const typeMap: Record<string, string> = {
    quotation: 'Quotation',
    invoice: 'Invoice',
    receipt: 'Receipt',
  };
  return typeMap[type] || type;
}

/**
 * Format a movement type for display.
 */
export function formatMovementType(type: string): string {
  const typeMap: Record<string, string> = {
    in_purchase: 'In - Purchase',
    in_return: 'In - Return',
    in_adjustment: 'In - Adjustment',
    in_transfer: 'In - Transfer',
    out_sale: 'Out - Sale',
    out_damage: 'Out - Damage',
    out_adjustment: 'Out - Adjustment',
    out_transfer: 'Out - Transfer',
  };
  return typeMap[type] || type;
}

/**
 * Format a payment method for display.
 */
export function formatPaymentMethod(method: string): string {
  const methodMap: Record<string, string> = {
    cash: 'Cash',
    card: 'Card',
    bank_transfer: 'Bank Transfer',
    mobile_money: 'Mobile Money',
    cheque: 'Cheque',
    other: 'Other',
  };
  return methodMap[method] || method;
}

/**
 * Truncate text with ellipsis.
 */
export function truncate(text: string, maxLen: number): string {
  if (text.length <= maxLen) return text;
  return text.slice(0, maxLen - 3) + '...';
}

/**
 * Generate a color hash from a string for avatar badges.
 */
export function hashToColor(str: string): string {
  let hash = 0;
  for (let i = 0; i < str.length; i++) {
    hash = str.charCodeAt(i) + ((hash << 5) - hash);
  }
  const hue = Math.abs(hash) % 360;
  return `hsl(${hue}, 70%, 90%)`;
}

/**
 * Format a phone number for display (basic).
 */
export function formatPhone(phone: string): string {
  // Keep it simple - just return as-is for now
  // Could be enhanced with libphonenumber-js later
  return phone;
}