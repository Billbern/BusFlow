import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useSetupBusiness } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ArrowLeft, Building, CheckCircle } from 'lucide-react';
import { useTranslations } from 'react-i18next';
import { z } from 'zod';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';

const schema = z.object({
  name: z.string().min(1, 'Business name required'),
  currency: z.string().default('USD'),
  locale: z.string().default('en-US'),
  timezone: z.string().default('UTC'),
  address_line1: z.string().optional(),
  phone: z.string().optional(),
  email: z.string().email().optional(),
  seed_demo: z.boolean().default(false),
});

export function SetupPage() {
  const t = useTranslations();
  const navigate = useNavigate();
  const setup = useSetupBusiness();

  const form = useForm<z.infer<typeof schema>>({
    resolver: zodResolver(schema),
    defaultValues: {
      name: '',
      currency: 'USD',
      locale: 'en-US',
      timezone: 'UTC',
      seed_demo: false,
    },
  });

  const onSubmit = async (data: z.infer<typeof schema>) => {
    const result = await setup.mutateAsync(data as any);
    if (result.ok) {
      navigate('/dashboard');
    }
  };

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <Link to="/" className="flex items-center gap-2 text-primary hover:underline">
          <ArrowLeft className="w-4 h-4" /> {t('common.back')}
        </Link>
        <h1 className="text-2xl font-bold">{t('setup.title')}</h1>
      </div>

      <p className="text-muted-foreground">{t('setup.subtitle')}</p>

      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.business_name')}</label>
            <Input {...form.register('name')} />
            {form.formState.errors.name && <p className="text-xs text-destructive">{form.formState.errors.name.message}</p>}
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.currency')}</label>
            <select {...form.register('currency')} className="w-full border border-input rounded-md px-3 py-2 bg-background">
              <option value="USD">USD</option>
              <option value="EUR">EUR</option>
              <option value="GBP">GBP</option>
              <option value="GHS">GHS</option>
              <option value="KES">KES</option>
              <option value="NGN">NGN</option>
              <option value="INR">INR</option>
              <option value="JPY">JPY</option>
            </select>
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.locale')}</label>
            <select {...form.register('locale')} className="w-full border border-input rounded-md px-3 py-2 bg-background">
              <option value="en-US">English</option>
              <option value="fr-FR">French</option>
              <option value="es-ES">Spanish</option>
              <option value="pt-PT">Portuguese</option>
            </select>
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.timezone')}</label>
            <select {...form.register('timezone')} className="w-full border border-input rounded-md px-3 py-2 bg-background">
              <option value="UTC">UTC</option>
              <option value="Africa/Accra">Accra</option>
              <option value="Africa/Nairobi">Nairobi</option>
              <option value="Asia/Kolkata">Kolkata</option>
              <option value="America/New_York">New York</option>
            </select>
          </div>
          <div className="md:col-span-2">
            <label className="block text-sm font-medium mb-1">{t('setup.address')}</label>
            <Input {...form.register('address_line1')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.phone')}</label>
            <Input {...form.register('phone')} />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('setup.email')}</label>
            <Input {...form.register('email')} type="email" />
          </div>
          <div>
            <label className="flex items-center gap-2">
              <input type="checkbox" {...form.register('seed_demo')} />
              {t('setup.seed_demo')}
            </label>
            <p className="text-xs text-muted-foreground">{t('setup.demo_description')}</p>
          </div>
        </div>

        <div className="flex justify-end gap-3 pt-6">
          <Button type="submit">
            {t('setup.finish')}
            <CheckCircle className="w-4 h-4 ml-2" />
          </Button>
        </div>
      </form>
    </div>
  );
}