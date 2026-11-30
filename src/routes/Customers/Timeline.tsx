import React from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { useCustomerTimeline } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { ArrowLeft, Users, Clock, FileText, CreditCard } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { useTranslations } from 'react-i18next';

export function CustomerTimeline() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { id } = useParams();
  const { data: timeline } = useCustomerTimeline(id || '');

  const events = timeline?.data || [];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/customers" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('customer_timeline.title')}</h1>
      </div>

      <div className="bg-card border border-border rounded-lg p-6">
        <div className="flex items-center justify-between mb-6">
          <div>
            <h2 className="text-lg font-bold">Customer Timeline</h2>
            <p className="text-muted-foreground text-sm">{events.length} events</p>
          </div>
        </div>

        {events.length === 0 ? (
          <div className="text-center py-12">
            <Users className="w-12 h-12 text-muted-foreground mx-auto mb-3" />
            <p className="text-muted-foreground">{t('customer_timeline.no_events')}</p>
          </div>
        ) : (
          <div className="relative border-l border-border pl-8">
            {events.map((event: any) => (
              <div key={event.entity_id} className="relative mb-8 pl-4">
                <div className="absolute -left-[9px] top-1 w-3 h-3 rounded-full bg-primary border-2 border-background"></div>
                <div className="flex items-start gap-3">
                  <div className="text-xs font-mono text-muted-foreground w-32">
                    {event.occurred_at}
                  </div>
                  <div className="flex-1">
                    <div className="flex items-center gap-2 mb-1">
                      <span className="inline-flex items-center rounded-md bg-muted px-2 py-0.5 text-xs font-medium">
                        {event.kind === 'document' ? <FileText className="w-3 h-3 mr-1" /> : <CreditCard className="w-3 h-3 mr-1" />}
                        {event.kind === 'document' ? t('customer_timeline.document_issued') : t('customer_timeline.payment_received')}
                      </span>
                      {event.doc_no && <span className="font-mono text-xs text-primary">{event.doc_no}</span>}
                    </div>
                    <p className="text-sm font-medium">{event.label}</p>
                    {event.amount_cents !== undefined && (
                      <p className="text-sm"><Money cents={event.amount_cents} /></p>
                    )}
                  </div>
                  <Link
                    to={event.kind === 'document' ? `/documents/${event.entity_id}` : `#`}
                    className="text-sm text-primary hover:underline"
                  >
                    {t('common.view')}
                  </Link>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}