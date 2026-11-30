import React from 'react';
import { useNavigate, Link, useSearchParams } from 'react-router-dom';
import { usePostPayment } from '@/lib/query/hooks';
import { useDocuments } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ArrowLeft, CreditCard, Save } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { useTranslations } from 'react-i18next';
import { z } from 'zod';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';

const schema = z.object({
  invoice_id: z.string(),
  amount_cents: z.coerce.number().positive(),
  method: z.string(),
  method_note: z.string().optional(),
  customer_id: z.string().optional(),
});

export function PaymentsNew() {
  const t = useTranslations();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const { data: documents } = useDocuments();
  const postPayment = usePostPayment();

  const invoiceId = searchParams.get('invoice_id') || '';
  const invoice = documents?.data?.find((d: any) => d.id === invoiceId);

  const form = useForm<z.infer<typeof schema>>({
    resolver: zodResolver(schema),
    defaultValues: {
      invoice_id: invoiceId,
      amount_cents: invoice?.outstanding_cents || 0,
      method: 'cash',
      customer_id: invoice?.customer_id || '',
    },
  });

  const onSubmit = async (data: z.infer<typeof schema>) => {
    const result = await postPayment.mutateAsync(data as any);
    if (result.ok) {
      navigate(`/documents/${invoiceId}`);
    }
  };

  return (
    <div className="max-w-lg mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <Link to={invoiceId ? `/documents/${invoiceId}` : '/documents'} className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('payments.post_payment')}</h1>
      </div>

      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <div className="bg-card border border-border rounded-lg p-6">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div>
              <label className="block text-sm font-medium mb-1">{t('payments.invoice')}</label>
              <Input value={invoice?.doc_no || ''} disabled className="bg-background" />
            </div>
            <div>
              <label className="block text-sm font-medium mb-1">{t('payments.customer')}</label>
              <Input value={invoice?.customer_name || 'Walk-in'} disabled className="bg-background" />
            </div>
            <div className="md:col-span-2">
              <label className="block text-sm font-medium mb-1">{t('payments.amount')}</label>
              <div className="flex items-center gap-2">
                <span className="text-muted-foreground">₵</span>
                <Input {...form.register('amount_cents', { valueAsNumber: true })} type="number" />
              </div>
              {form.formState.errors.amount_cents && <p className="text-xs text-destructive">{form.formState.errors.amount_cents.message}</p>}
            </div>
            <div>
              <label className="block text-sm font-medium mb-1">{t('payments.method')}</label>
              <select {...form.register('method')} className="w-full border border-input rounded-md px-3 py-2 bg-background">
                <option value="cash">{t('payments.cash')}</option>
                <option value="card">{t('payments.card')}</option>
                <option value="bank_transfer">{t('payments.bank_transfer')}</option>
                <option value="mobile_money">{t('payments.mobile_money')}</option>
                <option value="cheque">{t('payments.cheque')}</option>
                <option value="other">{t('payments.other')}</option>
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium mb-1">{t('payments.method_note')}</label>
              <Input {...form.register('method_note')} placeholder={t('payments.method_note')} />
            </div>
          </div>
        </div>

        <div className="flex justify-end gap-3 pt-4">
          <Button type="button" variant="outline" onClick={() => navigate(-1)}>
            {t('common.cancel')}
          </Button>
          <Button type="submit">
            <Save className="w-4 h-4 mr-2" /> {t('payments.post_payment_btn')}
          </Button>
        </div>
      </form>
    </div>
  );
}