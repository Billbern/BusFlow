import React from 'react';
import { useSettings } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useTranslations } from 'react-i18next';

export function SettingsPage() {
  const t = useTranslations();
  const { data: settings } = useSettings();

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">{t('settings.title')}</h1>
      <p className="text-muted-foreground">{t('settings.subtitle')}</p>

      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('settings.business_profile')}</h3>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div>
            <label className="block text-sm font-medium mb-1">Business Name</label>
            <Input defaultValue="My Business" className="bg-background" />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">Currency</label>
            <select className="w-full border border-input rounded-md px-3 py-2 bg-background">
              <option>USD</option>
              <option>EUR</option>
              <option>GBP</option>
            </select>
          </div>
        </div>
      </div>

      <div className="bg-card border border-border rounded-lg p-6">
        <h3 className="font-semibold mb-4">{t('settings.appearance')}</h3>
        <div className="space-y-3">
          <label className="flex items-center justify-between">
            <span>{t('settings.theme')}</span>
            <select className="border border-input rounded-md px-3 py-2 bg-background w-32">
              <option>{t('settings.light')}</option>
              <option selected>{t('settings.dark')}</option>
              <option>{t('settings.system')}</option>
            </select>
          </label>
        </div>
      </div>

      <Button variant="outline" className="w-full">
        {t('settings.save_settings')}
      </Button>
    </div>
  );
}