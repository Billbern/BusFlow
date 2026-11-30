import React from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { useDocument, useTraceDocument } from '@/lib/query/hooks';
import { usePostPayment } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Money } from '@/components/common/Money';
import { StatusPill } from '@/components/common/StatusPill';
import { ArrowLeft, Plus, CreditCard, Print, Share2, Download, ArrowRight, ShieldCheck, Clock } from 'lucide-react';
import { useTranslations } from 'react-i18next';

export function DocumentView() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { id } = useParams();
  const { data: doc } = useDocument(id || '');
  const { data: trace } = useTraceDocument(id || '');
  const postPayment = usePostPayment();

  const [paymentAmount, setPaymentAmount] = React.useState('');
  const [paymentMethod, setPaymentMethod] = React.useState('cash');

  if (!doc?.data) return null;

  const d = doc.data;
  const chain = trace?.data?.ancestors || [];
  const descendants = trace?.data?.descendants || [];
  const payments = trace?.data?.payments || [];
  const lineItems = trace?.data?.line_items || [];
  const auditEvents = trace?.data?.audit_events || [];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/documents" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => navigate(`/documents/${d.id}/void`)}>
            {t('document_view.void_document')}
          </Button>
          <Button onClick={() => {}}>
            <Print className="w-4 h-4 mr-2" /> {t('document_view.print_pdf')}
          </Button>
          <Button variant="outline">
            <Share2 className="w-4 h-4 mr-2" /> {t('document_view.share_pdf')}
          </Button>
        </div>
      </div>

      <div className="bg-card border border-border rounded-lg p-6">
        <div className="flex items-start justify-between gap-4 mb-6">
          <div>
            <h1 className="text-2xl font-bold">{d.doc_no}</h1>
            <p className="text-muted-foreground text-sm capitalize">{d.doc_type}</p>
          </div>
          <div className="flex items-center gap-2">
            <StatusPill status={d.status} />
            <span className="text-2xl font-bold"><Money cents={d.total_cents} /></span>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-6">
          <div className="p-4 bg-muted rounded-lg">
            <p className="text-xs text-muted-foreground uppercase font-semibold">{t('document_form.customer')}</p>
            <p className="text-sm font-medium">{d.customer_name || 'Walk-in'}</p>
          </div>
          <div className="p-4 bg-muted rounded-lg">
            <p className="text-xs text-muted-foreground uppercase font-semibold">{t('common.date')}</p>
            <p className="text-sm">{d.issue_date}</p>
          </div>
          <div className="p-4 bg-muted rounded-lg">
            <p className="text-xs text-muted-foreground uppercase font-semibold">{t('document_view.outstanding')}</p>
            <p className="text-sm font-medium text-destructive"><Money cents={d.outstanding_cents} /></p>
          </div>
        </div>

        {d.outstanding_cents > 0 && d.status !== 'void' && (
          <div className="bg-amber-50 border border-amber-200 rounded-lg p-4">
            <h3 className="font-semibold text-amber-800 mb-2">Record Payment</h3>
            <div className="flex gap-2">
              <Input
                type="number"
                placeholder="Amount"
                value={paymentAmount}
                onChange={(e) => setPaymentAmount(e.target.value)}
                className="flex-1"
              />
              <select
        )}
      </div>

      {/* Document Chain */}
      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('document_view.chain')}</h3>
        <div className="flex items-center gap-4 overflow-x-auto pb-4">
          {chain.map((c: any) => (
            <div key={c.id} className="flex items-center gap-2 shrink-0">
              <Link to={`/documents/${c.id}`} className="text-sm font-medium text-primary hover:underline">
                {c.doc_no}
              </Link>
              {c.id !== chain[chain.length - 1]?.id && <ArrowRight className="w-3 h-3 text-muted-foreground" />}
            </div>
          ))}
          <div className="flex items-center gap-2 shrink-0">
            <span className="text-sm font-medium">{d.doc_no}</span>
            {descendants.length > 0 && (
              <div className="flex items-center gap-2">
                <ArrowRight className="w-3 h-3 text-muted-foreground" />
                <span className="text-xs text-muted-foreground">+{descendants.length} more</span>
              </div>
            )}
          </div>
        </div>
      </div>

      {/* Line Items */}
      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('document_view.line_items_header')}</h3>
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead>
              <tr className="bg-muted/50 text-muted-foreground border-b border-border">
                <th className="p-3 text-left">{t('document_form.description')}</th>
                <th className="p-3 text-right">{t('document_form.qty')}</th>
                <th className="p-3 text-right">{t('document_form.unit_price')}</th>
                <th className="p-3 text-right">{t('document_form.line_total')}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {lineItems.map((li: any) => (
                <tr key={li.id} className="hover:bg-accent/50">
                  <td className="p-3">{li.description}</td>
                  <td className="p-3 text-right">{li.qty}</td>
                  <td className="p-3 text-right"><Money cents={li.unit_price_cents} /></td>
                  <td className="p-3 text-right font-medium"><Money cents={li.total_cents} /></td>
                </tr>
              ))}
            </tbody>
            <tfoot>
              <tr className="border-t border-border font-bold">
                <td className="p-3 text-right" colSpan="3">Total</td>
                <td className="p-3 text-right"><Money cents={d.total_cents} /></td>
              </tr>
            </tfoot>
          </table>
        </div>
      </div>

      {/* Payments */}
      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('document_view.payments')}</h3>
        {payments.length === 0 ? (
          <p className="text-muted-foreground">{t('document_view.no_payments')}</p>
        ) : (
          <div className="divide-y divide-border">
            {payments.map((p: any) => (
              <div key={p.id} className="p-4 flex items-center justify-between">
                <div>
                  <p className="text-sm font-medium capitalize">{p.method}</p>
                  {p.method_note && <p className="text-xs text-muted-foreground">{p.method_note}</p>}
                </div>
                <div className="text-right">
                  <p className="text-sm font-medium"><Money cents={Math.abs(p.amount_cents)} /></p>
                  <p className="text-xs text-muted-foreground">{p.paid_at}</p>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Audit Trail */}
      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('document_view.audit_trail')}</h3>
        {auditEvents.length === 0 ? (
          <p className="text-muted-foreground">{t('document_view.no_audit_events')}</p>
        ) : (
          <div className="divide-y divide-border">
            {auditEvents.map((e: any) => (
              <div key={e.id} className="p-4 flex items-start gap-3">
                <div className="w-6 h-6 rounded-full bg-primary/10 flex items-center justify-center text-primary text-xs font-bold shrink-0">
                  {e.action.charAt(0).toUpperCase()}
                </div>
                <div className="flex-1">
                  <p className="text-sm font-medium">{e.note || e.action}</p>
                  <p className="text-xs text-muted-foreground">{e.occurred_at}</p>
                </div>
                <span className="text-xs text-muted-foreground font-mono">{e.action}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
                value={paymentMethod}
                onChange={(e) => setPaymentMethod(e.target.value)}
                className="border border-input rounded-md px-3 py-2 bg-background text-sm"
              >
                <option value="cash">Cash</option>
                <option value="card">Card</option>
                <option value="bank_transfer">Bank Transfer</option>
                <option value="mobile_money">Mobile Money</option>
              </select>
              <Button onClick={() => {}}>Post</Button>
            </div>
          </div>
        )}