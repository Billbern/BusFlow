import React from 'react';
import { Button } from '@/components/ui/button';
import { Plus, LayoutDashboard, FileText, Users, Package } from 'lucide-react';
import { useTranslation } from 'react-i18next';

interface EmptyStateProps {
  icon: React.ReactNode;
  title: string;
  description: string;
  actionLabel?: string;
  actionOnClick?: () => void;
  actionVariant?: 'default' | 'outline' | 'secondary' | 'ghost';
}

export function EmptyState({
  icon,
  title,
  description,
  actionLabel,
  actionOnClick,
  actionVariant = 'default',
}: EmptyStateProps) {
  const [t] = useTranslation();

  return (
    <div className="flex flex-col items-center justify-center text-center py-12 px-4">
      <div className="w-16 h-16 rounded-xl bg-muted flex items-center justify-center mb-4">
        {icon}
      </div>
      <h3 className="text-lg font-medium text-foreground mb-2">{title}</h3>
      <p className="text-muted-foreground max-w-sm mb-6">{description}</p>
      {actionLabel && actionOnClick && (
        <Button variant={actionVariant} onClick={actionOnClick}>
          {actionLabel}
        </Button>
      )}
    </div>
  );
}

const icons: Record<string, React.ReactNode> = {
  dashboard: <LayoutDashboard className="w-8 h-8 text-muted-foreground" />,
  document: <FileText className="w-8 h-8 text-muted-foreground" />,
  customer: <Users className="w-8 h-8 text-muted-foreground" />,
  product: <Package className="w-8 h-8 text-muted-foreground" />,
  plus: <Plus className="w-8 h-8 text-muted-foreground" />,
};

export function DocumentsEmpty({ onCreate }: { onCreate: () => void }) {
  const [t] = useTranslation();
  return (
    <EmptyState
      icon={icons.document}
      title={t('documents.no_documents')}
      description={t('documents.create_first')}
      actionLabel={t('documents.create_document')}
      actionOnClick={onCreate}
      actionVariant="default"
    />
  );
}

export function CustomersEmpty({ onCreate }: { onCreate: () => void }) {
  const [t] = useTranslation();
  return (
    <EmptyState
      icon={icons.customer}
      title={t('customers.no_customers')}
      description={t('customers.create_first_customer')}
      actionLabel={t('customers.create_customer')}
      actionOnClick={onCreate}
      actionVariant="default"
    />
  );
}

export function ProductsEmpty({ onCreate }: { onCreate: () => void }) {
  const [t] = useTranslation();
  return (
    <EmptyState
      icon={icons.product}
      title={t('products.no_products')}
      description={t('products.create_first_product')}
      actionLabel={t('products.create_product')}
      actionOnClick={onCreate}
      actionVariant="default"
    />
  );
}
