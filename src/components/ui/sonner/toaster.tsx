import * as React from 'react';
import { useToast, ToastProps } from '@/components/ui/use-toast';
import { X, CheckCircle, AlertTriangle, AlertCircle } from 'lucide-react';

const TOASTER_LIMIT = 5;
const TOAST_REMOVE_DELAY = 5000;

export function ToastProvider({ children }: { children: React.ReactNode }) {
  const { toast, toasts } = useToast();

  React.useEffect(() => {
    toasts.forEach((t) => {
      if (!t.open && t.createdAt) {
        setTimeout(() => {
          // cleanup
        }, TOAST_REMOVE_DELAY);
      }
    });
  }, [toasts]);

  return (
    <div className="fixed top-0 right-0 z-50 p-4 flex flex-col gap-2 pointer-events-none">
      {toasts.map((t) => (
        <Toast key={t.id} toast={t} />
      ))}
    </div>
  );
}

interface ToastItemProps {
  toast: ToastProps & { createdAt: number; open?: boolean };
}

function Toast({ toast }: ToastItemProps) {
  const { title, description, variant = 'default', action } = toast;

  const getIcon = () => {
    switch (variant) {
      case 'destructive':
        return <AlertCircle className="w-5 h-5 text-destructive" />;
      case 'success':
        return <CheckCircle className="w-5 h-5 text-green-600" />;
      default:
        return <AlertTriangle className="w-5 h-5 text-warning" />;
    }
  };

  const getColor = () => {
    switch (variant) {
      case 'destructive':
        return 'bg-destructive text-destructive-foreground';
      case 'success':
        return 'bg-green-600 text-white';
      default:
        return 'bg-primary text-primary-foreground';
    }
  };

  return (
    <div
      className={cn(
        'flex items-start gap-3 p-4 rounded-lg border shadow-lg backdrop-blur pointer-events-auto',
        getColor()
      )}
    >
      {getIcon()}
      <div className="flex-1">
        {title && <h4 className="font-medium sm:leading-tight">{title}</h4>}
        {description && <div className="text-sm opacity-90">{description}</div>}
      </div>
      {action && <div className="ml-4">{action}</div>}
    </div>
  );
}

import { cn } from '@/components/ui/utils';