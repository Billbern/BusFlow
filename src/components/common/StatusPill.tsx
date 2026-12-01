import { cn } from '@/components/ui/utils';
import { formatStatus } from '@/lib/format';

type StatusVariant = 'draft' | 'sent' | 'partial' | 'paid' | 'void' | 'accepted' | 'rejected' | 'expired';

const statusStyles: Record<StatusVariant, string> = {
  draft: 'bg-gray-100 text-gray-700 border-gray-200',
  sent: 'bg-blue-100 text-blue-700 border-blue-200',
  partial: 'bg-orange-100 text-orange-700 border-orange-200',
  paid: 'bg-green-100 text-green-700 border-green-200',
  void: 'bg-red-100 text-red-700 border-red-200',
  accepted: 'bg-purple-100 text-purple-700 border-purple-200',
  rejected: 'bg-gray-100 text-gray-700 border-gray-200',
  expired: 'bg-gray-100 text-gray-500 border-gray-200',
};

interface StatusPillProps {
  status: string;
  className?: string;
}

export function StatusPill({ status, className }: StatusPillProps) {
  const variant = status as StatusVariant;
  const base = 'inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium border';
  return (
    <span className={cn(base, statusStyles[variant] || statusStyles.draft, className)}>
      {formatStatus(status)}
    </span>
  );
}