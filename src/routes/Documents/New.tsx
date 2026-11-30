import React, { useState, useEffect } from 'react';
import { useNavigate, useParams, Link } from 'react-router-dom';
import { useCreateDocument, useAddLineItem, useIssueDocument, useCustomers, useProducts } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { Plus, Minus, Save, Check, ArrowLeft, CreditCard, FileText, User, Package, Trash2 } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { useTranslations } from 'react-i18next';

const lineItemSchema = z.object({
  description: z.string().min(1, 'Description required'),
  product_id: z.string().optional(),
  qty: z.coerce.number().positive(),
  unit_price_cents: z.coerce.number().nonnegative(),
  line_disc_pct: z.coerce.number().min(0).max(100),
  line_tax_rate: z.coerce.number().nonnegative(),
  line_tax_label: z.string().optional(),
});

const documentSchema = z.object({
  customer_id: z.string().optional(),
  doc_type: z.string(),
  issue_date: z.string(),
  due_date: z.string().optional(),
  expiry_date: z.string().optional(),
  currency: z.string().default('USD'),
  notes: z.string().optional(),
  line_items: z.array(lineItemSchema).min(1, 'At least one line item required'),
});

interface LineItemForm {
  description: string;
  product_id?: string;
  qty: number;
  unit_price_cents: number;
  line_disc_pct: number;
  line_tax_rate: number;
  line_tax_label?: string;
}

export function DocumentNew() {
  const t = useTranslations();
  const navigate = useNavigate();
  const params = useParams();
  const { data: customers } = useCustomers();
  const { data: products } = useProducts();
  const createDoc = useCreateDocument();
  const addLineItem = useAddLineItem();
  const issueDoc = useIssueDocument();

  const [docType, setDocType] = useState(params.type || 'invoice');
  const [lineItems, setLineItems] = useState<LineItemForm[]>([
    { description: '', qty: 1, unit_price_cents: 0, line_disc_pct: 0, line_tax_rate: 0 },
  ]);

  const form = useForm<z.infer<typeof documentSchema>>({
    resolver: zodResolver(documentSchema),
    defaultValues: {
      customer_id: '',
      doc_type: docType,
      issue_date: new Date().toISOString().split('T')[0],
      currency: 'USD',
      notes: '',
      line_items: lineItems,
    },
  });

  useEffect(() => {
    form.setValue('doc_type', docType);
  }, [docType, form]);

  const addLine = () => {
    setLineItems([...lineItems, { description: '', qty: 1, unit_price_cents: 0, line_disc_pct: 0, line_tax_rate: 0 }]);
  };

  const removeLine = (index: number) => {
    setLineItems(lineItems.filter((_, i) => i !== index));
  };

  const updateLine = (index: number, field: keyof LineItemForm, value: any) => {
    const newItems = [...lineItems];
    newItems[index] = { ...newItems[index], [field]: value };
    setLineItems(newItems);
    form.setValue('line_items', newItems);
  };

  const subtotal = lineItems.reduce((sum, li) => sum + li.qty * li.unit_price_cents, 0);
  const discount = lineItems.reduce((sum, li) => sum + (li.qty * li.unit_price_cents * li.line_disc_pct) / 100, 0);
  const tax = lineItems.reduce((sum, li) => sum + (li.qty * li.unit_price_cents * (1 - li.line_disc_pct / 100) * li.line_tax_rate) / 100, 0);
  const total = subtotal - discount + tax;

      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="md:col-span-2">
            <label className="block text-sm font-medium mb-1">{t('document_form.document_type')}</label>
            <div className="flex gap-2">
              <Button variant={docType === 'invoice' ? 'default' : 'outline'} size="sm" onClick={() => setDocType('invoice')}>
                {t('document_form.invoice')}
              </Button>
              <Button variant={docType === 'quotation' ? 'default' : 'outline'} size="sm" onClick={() => setDocType('quotation')}>
                {t('document_form.quote')}
              </Button>
              <Button variant={docType === 'receipt' ? 'default' : 'outline'} size="sm" onClick={() => setDocType('receipt')}>
                {t('document_form.receipt')}
              </Button>
            </div>
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('document_form.customer')}</label>
            <select
              value={form.watch('customer_id') || ''}
              onChange={(e) => form.setValue('customer_id', e.target.value || undefined)}
              className="w-full border border-input rounded-md px-3 py-2 bg-background"
            >
              <option value="">{t('document_form.select_customer')}</option>
              {customers?.data?.map((c: any) => (
        <div className="border border-border rounded-lg p-4">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold">{t('document_form.line_items')}</h3>
            <Button variant="outline" size="sm" onClick={addLine}>
              <Plus className="w-4 h-4" /> {t('document_form.add_line_item')}
            </Button>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead className="bg-muted/50">
                <tr>
                  <th className="p-3 text-left">{t('document_form.description')}</th>
                  <th className="p-3 text-left">{t('document_form.product')}</th>
                  <th className="p-3 text-right">{t('document_form.qty')}</th>
                  <th className="p-3 text-right">{t('document_form.unit_price')}</th>
                  <th className="p-3 text-right">{t('document_form.discount_pct')}</th>
                  <th className="p-3 text-right">{t('document_form.tax_rate')}</th>
                  <th className="p-3 text-right">{t('document_form.line_total')}</th>
                  <th className="p-3 text-center"></th>
                </tr>
              </thead>
              <tbody>
                {lineItems.map((li, idx) => (
                  <tr key={idx} className="border-b border-border">
                    <td className="p-3">
                      <Input value={li.description} onChange={(e) => updateLine(idx, 'description', e.target.value)} />
                    </td>
                    <td className="p-3">
                      <select
                        value={li.product_id || ''}
                        onChange={(e) => updateLine(idx, 'product_id', e.target.value || undefined)}
                        className="w-full border border-input rounded-md px-2 py-1 bg-background"
                      >
                        <option value="">{t('common.optional')}</option>
                        {products?.data?.map((p: any) => (
                          <option key={p.id} value={p.id}>{p.name}</option>
                        ))}
                      </select>
                    </td>
                    <td className="p-3 text-right">
                      <Input type="number" value={li.qty} onChange={(e) => updateLine(idx, 'qty', parseFloat(e.target.value) || 0)} />
                    </td>
                    <td className="p-3 text-right">
                      <Input type="number" value={li.unit_price_cents} onChange={(e) => updateLine(idx, 'unit_price_cents', parseInt(e.target.value) || 0)} />
                    </td>
                    <td className="p-3 text-right">
                      <Input type="number" value={li.line_disc_pct} onChange={(e) => updateLine(idx, 'line_disc_pct', parseFloat(e.target.value) || 0)} />
                    </td>
                    <td className="p-3 text-right">
                      <Input type="number" value={li.line_tax_rate} onChange={(e) => updateLine(idx, 'line_tax_rate', parseFloat(e.target.value) || 0)} />
                    </td>
                    <td className="p-3 text-right font-medium">
                      <Money cents={Math.round(li.qty * li.unit_price_cents * (1 - li.line_disc_pct / 100) * (1 + li.line_tax_rate / 100))} />
                    </td>
                    <td className="p-3 text-center">
                      <Button variant="destructive" size="sm" onClick={() => removeLine(idx)} disabled={lineItems.length === 1}>
                        <Trash2 className="w-4 h-4" />
                      </Button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>

        <div className="bg-muted rounded-lg p-4">
          <div className="flex justify-between text-sm mb-1">
            <span>{t('document_form.subtotal')}</span>
            <span><Money cents={Math.round(subtotal)} /></span>
          </div>
          <div className="flex justify-between text-sm mb-1">
            <span>{t('document_form.discount')}</span>
            <span className="text-muted-foreground">-<Money cents={Math.round(discount)} /></span>
          </div>
          <div className="flex justify-between text-sm mb-1">
            <span>{t('document_form.tax')}</span>
            <span><Money cents={Math.round(tax)} /></span>
          </div>
          <div className="flex justify-between text-base font-bold border-t border-border pt-2">
            <span>{t('document_form.total_due')}</span>
            <span><Money cents={Math.round(total)} /></span>
          </div>
        </div>

        <div className="flex justify-end gap-3 pt-4">
          <Button type="button" variant="outline" onClick={() => form.handleSubmit(onSubmit)()}>
            <Save className="w-4 h-4 mr-2" /> {t('document_form.save_draft')}
          </Button>
          <Button type="submit">
            {docType === 'invoice' ? t('document_form.issue_as', { type: t('document_form.invoice') }) : t('document_form.issue')}
            <Check className="w-4 h-4 ml-2" />
          </Button>
        </div>
      </form>
    </div>
  );
}
                <option key={c.id} value={c.id}>{c.name}</option>
              ))}
            </select>
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('document_form.issue_date')}</label>
            <Input type="date" value={form.watch('issue_date')} onChange={(e) => form.setValue('issue_date', e.target.value)} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('document_form.due_date')}</label>
            <Input type="date" value={form.watch('due_date') || ''} onChange={(e) => form.setValue('due_date', e.target.value || undefined)} />
          </div>
        </div>
  const onSubmit = async (data: z.infer<typeof documentSchema>) => {
    const result = await createDoc.mutateAsync(data as any);
    if (result.ok && result.data) {
      navigate(`/documents/${result.data.id}`);
    }
  };

  const onIssue = async () => {
    const result = await createDoc.mutateAsync(form.getValues() as any);
    if (result.ok && result.data) {
      await issueDoc.mutateAsync({ document_id: result.data.id });
      navigate(`/documents/${result.data.id}`);
    }
  };

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/documents" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('document_form.new_document')}</h1>
      </div>