import React from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { useProductTrace } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { ArrowLeft, Package, Clock, CreditCard } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { useTranslations } from 'react-i18next';

export function ProductTrace() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { id } = useParams();
  const { data: trace } = useProductTrace(id || '');

  const events = trace?.data || [];
  const currentStock = events.reduce((sum: number, e: any) => sum + (e.qty || 0), 0);

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/products" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('product_trace.title')}</h1>
      </div>

      <div className="bg-card border border-border rounded-lg p-6">
        <div className="flex items-center justify-between mb-6">
          <div>
            <h2 className="text-lg font-bold">{t('product_trace.current_stock')}</h2>
            <p className="text-muted-foreground text-sm">All movements and sales</p>
          </div>
          <div className="text-right">
            <div className="text-3xl font-bold"><Money cents={Math.round(currentStock * 100)} /></div>
            <p className="text-sm text-muted-foreground">units in stock</p>
          </div>
        </div>

        {events.length === 0 ? (
          <div className="text-center py-12">
            <Package className="w-12 h-12 text-muted-foreground mx-auto mb-3" />
            <p className="text-muted-foreground">{t('product_trace.no_movements')}</p>
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="bg-muted/50 text-muted-foreground border-b border-border">
                  <th className="p-3 text-left">{t('product_trace.movement_type')}</th>
                  <th className="p-3 text-right">{t('product_trace.quantity')}</th>
                  <th className="p-3">{t('common.date')}</th>
                  <th className="p-3 text-left">{t('product_trace.linked_document')}</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border">
                {events.map((e: any) => (
                  <tr key={e.entity_id} className="hover:bg-accent/50">
                    <td className="p-3 capitalize">{e.action}</td>
                    <td className="p-3 text-right font-medium">
                      {e.qty > 0 ? `+${e.qty}` : e.qty}
                    </td>
                    <td className="p-3 text-sm text-muted-foreground">{e.occurred_at}</td>
                    <td className="p-3 text-sm text-muted-foreground font-mono">{e.linked_doc || '-'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}