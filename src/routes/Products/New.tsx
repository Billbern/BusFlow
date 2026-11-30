import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useCreateProduct } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ArrowLeft, Package, Save } from 'lucide-react';
import { useTranslations } from 'react-i18next';
import { z } from 'zod';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';

const schema = z.object({
  name: z.string().min(1, 'Name required'),
  sku: z.string().optional(),
  default_price_cents: z.coerce.number().nonnegative().default(0),
  unit: z.string().default('pcs'),
  track_stock: z.boolean().default(false),
});

export function ProductNew() {
  const t = useTranslations();
  const navigate = useNavigate();
  const createProduct = useCreateProduct();

  const form = useForm<z.infer<typeof schema>>({
    resolver: zodResolver(schema),
    defaultValues: { unit: 'pcs', track_stock: false },
  });

  const onSubmit = async (data: z.infer<typeof schema>) => {
    const result = await createProduct.mutateAsync(data as any);
    if (result.ok && result.data) {
      navigate(`/products/${result.data.id}/trace`);
    }
  };

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/products" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('product_form.new_product')}</h1>
      </div>

      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div>
            <label className="block text-sm font-medium mb-1">{t('product_form.name')}</label>
            <Input {...form.register('name')} />
            {form.formState.errors.name && <p className="text-xs text-destructive">{form.formState.errors.name.message}</p>}
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('product_form.sku')}</label>
            <Input {...form.register('sku')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('product_form.default_price')}</label>
            <Input {...form.register('default_price_cents', { valueAsNumber: true })} type="number" />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('product_form.unit')}</label>
            <Input {...form.register('unit')} placeholder={t('product_form.unit_placeholder')} />
          </div>
          <div>
            <label className="flex items-center gap-2">
              <input type="checkbox" {...form.register('track_stock')} />
              {t('product_form.track_stock')}
            </label>
          </div>
        </div>

        <div className="flex justify-end gap-3 pt-4">
          <Button type="button" variant="outline" onClick={() => navigate('/products')}>
            {t('common.cancel')}
          </Button>
          <Button type="submit">
            <Save className="w-4 h-4 mr-2" /> {t('product_form.save')}
          </Button>
        </div>
      </form>
    </div>
  );
}