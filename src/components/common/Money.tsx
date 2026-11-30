import { formatMoney } from '@/lib/format';

interface MoneyProps {
  cents: number;
  currency?: string;
  exponent?: number;
  locale?: string;
  className?: string;
}

export function Money({ cents, currency = 'USD', exponent = 2, locale = 'en-US', className }: MoneyProps) {
  return (
    <span className={className}>{formatMoney(cents, currency, exponent, locale)}</span>
  );
}

interface OutstandingMoneyProps extends MoneyProps {
  outstanding?: boolean;
}

export function OutstandingMoney({ cents, outstanding = false, ...rest }: OutstandingMoneyProps) {
  const color = outstanding ? 'text-orange-600 dark:text-orange-400' : 'text-foreground';
  return (
    <span className={cn('font-mono text-sm', color, rest.className)}>
      {formatMoney(cents, rest.currency, rest.exponent, rest.locale)}
    </span>
  );
}

function cn(...classes: (string | boolean | undefined | null)[]): string {
  return classes.filter(Boolean).join(' ');
}