import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useCustomers } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Search, Users, UserPlus } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { CustomersEmpty } from '@/components/common/EmptyState';
import { useTranslations } from 'react-i18next';

export function CustomersList() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { data: customers } = useCustomers();
  const [search, setSearch] = React.useState('');

  const filtered = (customers?.data || []).filter((c: any) =>
    c.name.toLowerCase().includes(search.toLowerCase())
  );

  return (
    <div className="space-y-6">
      <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">{t('customers.title')}</h1>
          <p className="text-muted-foreground">{t('customers.subtitle')}</p>
        </div>
        <Button onClick={() => navigate('/customers/new')}>
          <UserPlus className="w-4 h-4 mr-2" /> {t('customers.create_customer')}
        </Button>
      </div>

      <div className="relative">
        <Search className="absolute left-3 top-3 h-4 w-4 text-muted-foreground" />
        <Input
          placeholder={t('customers.search_placeholder')}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="pl-10"
        />
      </div>

      {filtered.length === 0 ? (
        <CustomersEmpty onCreate={() => navigate('/customers/new')} />
      ) : (
        <div className="bg-card border border-border rounded-lg overflow-hidden">
          <table className="w-full text-left">
            <thead>
              <tr className="bg-muted/50 text-sm text-muted-foreground border-b border-border">
                <th className="p-4">{t('customers.name')}</th>
                <th className="p-4">{t('customers.phone')}</th>
                <th className="p-4">{t('customers.email')}</th>
                <th className="p-4 text-right">{t('customers.balance')}</th>
                <th className="p-4">{t('common.actions')}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {filtered.map((c: any) => (
                <tr key={c.id} className="hover:bg-accent/50 transition-colors group cursor-pointer" onClick={() => navigate(`/customers/${c.id}`)}>
                  <td className="p-4 font-medium">{c.name}</td>
                  <td className="p-4 text-sm text-muted-foreground">{c.phone || '-'}</td>
                  <td className="p-4 text-sm text-muted-foreground">{c.email || '-'}</td>
                  <td className="p-4 text-right font-medium"><Money cents={c.balance_cents || 0} /></td>
                  <td className="p-4">
                    <Link to={`/customers/${c.id}`} className="text-sm text-primary hover:underline">
                      {t('common.view')}
                    </Link>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}