import React, { useState } from 'react';
import { useCreateBackup, useRestoreBackup } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Save, Download, Upload, ShieldCheck } from 'lucide-react';
import { useTranslation } from 'react-i18next';

export function BackupPage() {
  const [t] = useTranslation();
  const [passphrase, setPassphrase] = useState('');
  const [destination, setDestination] = useState('');
  const [archivePath, setArchivePath] = useState('');
  const [restorePassphrase, setRestorePassphrase] = useState('');

  const createBackup = useCreateBackup();
  const restoreBackup = useRestoreBackup();

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">{t('backup.title')}</h1>
      <p className="text-muted-foreground">{t('backup.subtitle')}</p>

      <div className="bg-card border border-border rounded-lg p-6 space-y-6">
        <h3 className="font-semibold">{t('backup.create_backup')}</h3>
        <form onSubmit={(e) => {
          e.preventDefault();
          createBackup.mutate({ passphrase, destination });
        }} className="space-y-4">
          <div>
            <label className="block text-sm font-medium mb-1">{t('backup.passphrase')}</label>
            <Input
              type="password"
              placeholder={t('backup.passphrase_placeholder')}
              value={passphrase}
              onChange={(e) => setPassphrase(e.target.value)}
            />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('backup.destination')}</label>
            <div className="flex gap-2">
              <Input value={destination} onChange={(e) => setDestination(e.target.value)} />
              <Button type="button">{t('backup.browse')}</Button>
            </div>
          </div>
          <Button type="submit">
            <Save className="w-4 h-4 mr-2" /> {t('backup.create')}
          </Button>
        </form>
      </div>

      <div className="bg-card border border-border rounded-lg p-6 space-y-6">
        <h3 className="font-semibold">{t('backup.restore_backup')}</h3>
        <form onSubmit={(e) => {
          e.preventDefault();
          restoreBackup.mutate({ archivePath, passphrase: restorePassphrase });
        }} className="space-y-4">
          <div>
            <label className="block text-sm font-medium mb-1">{t('backup.archive_path')}</label>
            <div className="flex gap-2">
              <Input value={archivePath} onChange={(e) => setArchivePath(e.target.value)} />
              <Button type="button">{t('backup.browse')}</Button>
            </div>
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">{t('backup.passphrase')}</label>
            <Input
              type="password"
              value={restorePassphrase}
              onChange={(e) => setRestorePassphrase(e.target.value)}
            />
          </div>
          <Button type="submit">
            <Upload className="w-4 h-4 mr-2" /> {t('backup.restore')}
          </Button>
        </form>
      </div>

      <div className="bg-muted rounded-lg p-6">
        <h3 className="font-semibold mb-2">{t('backup.last_backup')}</h3>
        <p className="text-muted-foreground">{t('backup.never')}</p>
      </div>
    </div>
  );
}

