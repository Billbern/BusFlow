import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useCreateCustomer } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ArrowLeft, Users, Save } from 'lucide-react';
import { useTranslations } from 'react-i18next';
import { z } from 'zod';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';

const schema = z.object({
  name: z.string().min(1, 'Name required'),
  phone: z.string().optional(),
  whatsapp: z.string().optional(),
  email: z.string().email().optional(),
  address_line1: z.string().optional(),
  address_line2: z.string().optional(),
  city: z.string().optional(),
  state: z.string().optional(),
  postal_code: z.string().optional(),
  country: z.string().optional(),
  notes: z.string().optional(),
  is_walkin: z.boolean().default(false),
});

export function CustomerNew() {
  const t = useTranslations();
  const navigate = useNavigate();
  const createCustomer = useCreateCustomer();

  const form = useForm<z.infer<typeof schema>>({
    resolver: zodResolver(schema),
    defaultValues: { is_walkin: false },
  });

  const onSubmit = async (data: z.infer<typeof schema>) => {
    const result = await createCustomer.mutateAsync(data as any);
    if (result.ok && result.data) {
      navigate(`/customers/${result.data.id}`);
    }
  };

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/customers" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-xl font-bold">{t('customer_form.new_customer')}</h1>
      </div>

      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.name')}</label>
            <Input {...form.register('name')} />
            {form.formState.errors.name && <p className="text-xs text-destructive">{form.formState.errors.name.message}</p>}
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.phone')}</label>
            <Input {...form.register('phone')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.whatsapp')}</label>
            <Input {...form.register('whatsapp')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.email')}</label>
            <Input {...form.register('email')} />
            {form.formState.errors.email && <p className="text-xs text-destructive">{form.formState.errors.email.message}</p>}
          </div>
          <div className="md:col-span-2">
            <label className="block text-sm font-medium mb-1">{t('customer_form.address_line1')}</label>
            <Input {...form.register('address_line1')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.address_line2')}</label>
            <Input {...form.register('address_line2')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.city')}</label>
            <Input {...form.register('city')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.state')}</label>
            <Input {...form.register('state')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.postal_code')}</label>
            <Input {...form.register('postal_code')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('customer_form.country')}</label>
            <Input {...form.register('country')} />
          </div>
          <div className="md:col-span-2">
            <label className="block text-sm font-medium mb-1">{t('customer_form.notes')}</label>
            <Input {...form.register('notes')} />
          </div>
          <div>
            <label className="flex items-center gap-2">
              <input type="checkbox" {...form.register('is_walkin')} />
              {t('customer_form.is_walkin')}
            </label>
          </div>
        </div>

        <div className="flex justify-end gap-3 pt-4">
          <Button type="button" variant="outline" onClick={() => navigate('/customers')}>
            {t('common.cancel')}
          </Button>
          <Button type="submit">
            <Save className="w-4 h-4 mr-2" /> {t('customer_form.save')}
          </Button>
        </div>
      </form>
    </div>
  );
}