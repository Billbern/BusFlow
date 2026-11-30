import React, { useEffect } from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useOutstandingInvoices } from '@/lib/query/hooks';
import { useCustomers } from '@/lib/query/hooks';
import { Money } from '@/components/common/Money';
import { StatusPill } from '@/components/common/StatusPill';
import { Button } from '@/components/ui/button';
import { ChevronRight, Clock, CreditCard, Package, DollarSign, AlertCircle } from 'lucide-react';
import { useTranslations } from 'react-i18next';
import { cn } from '@/components/ui/utils';

export function Dashboard() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { data: outstanding } = useOutstandingInvoices();
  const { data: customers } = useCustomers();

  const totalOwed = outstanding?.data?.reduce((sum, d: any) => sum + d.outstanding_cents, 0) || 0;
  const overdueCount = outstanding?.data?.filter((d: any) => d.status === 'sent').length || 0;

  const recentItems = outstanding?.data?.slice(0, 5).map((doc: any) => ({
    id: doc.id,
    label: doc.doc_no,
    customer: doc.customer_name || 'Walk-in',
    amount: doc.outstanding_cents,
    status: doc.status,
    date: doc.issue_date,
  })) || [];

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">{t('dashboard.title')}</h1>
          <p className="text-muted-foreground">{t('dashboard.subtitle')}</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" size="sm" onClick={() => navigate('/documents/new?type=invoice')}>
            <DollarSign className="w-4 h-4 mr-2" /> {t('dashboard.new_invoice')}
          </Button>
          <Button variant="outline" size="sm" onClick={() => navigate('/documents/new?type=receipt')}>
            <CreditCard className="w-4 h-4 mr-2" /> {t('dashboard.new_receipt')}
          </Button>
          <Button variant="outline" size="sm" onClick={() => navigate('/documents/new?type=quotation')}>
            <Package className="w-4 h-4 mr-2" /> {t('dashboard.new_quote')}
          </Button>
        </div>
      </div>
      {/* Key Metrics */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="bg-card rounded-lg p-5 border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-muted-foreground">{t('dashboard.owed_to_you')}</p>
              <p className="text-3xl font-bold"><Money cents={totalOwed} /></p>
              <p className="text-xs text-muted-foreground">
                {customers?.data?.length || 0} {t('dashboard.customers_owing')} · {overdueCount} {t('dashboard.overdue')}
              </p>
            </div>
            <div className="w-12 h-12 rounded-lg bg-orange-100 flex items-center justify-center">
              <DollarSign className="w-6 h-6 text-orange-600" />
            </div>
          </div>
        </div>

        <div className="bg-card rounded-lg p-5 border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-muted-foreground">{t('dashboard.today_sales')}</p>
              <p className="text-3xl font-bold"><Money cents={0} /></p>
              <p className="text-xs text-muted-foreground">₵0.00 collected today</p>
            </div>
            <div className="w-12 h-12 rounded-lg bg-blue-100 flex items-center justify-center">
              <CreditCard className="w-6 h-6 text-blue-600" />
            </div>
          </div>
        </div>

        <div className="bg-card rounded-lg p-5 border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-muted-foreground">{t('dashboard.this_month')}</p>
              <p className="text-3xl font-bold"><Money cents={0} /></p>
        </div>
      </div>

      {/* Backup Reminder Banner */}
      <div className="bg-amber-50 border border-amber-200 rounded-lg p-4 flex items-center gap-3">
        <AlertCircle className="w-5 h-5 text-amber-600" />
        <div className="flex-1">
          <p className="text-sm text-amber-800">{t('dashboard.backup_reminder', { days: 7 })}</p>
        </div>
        <Button variant="outline" size="sm" onClick={() => navigate('/backup')}>
          {t('dashboard.backup_now')}
        </Button>
      </div>

      {/* Quick Actions Grid */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="bg-card border border-border rounded-lg p-5 hover:bg-accent cursor-pointer transition-colors group" onClick={() => navigate('/documents/new?type=invoice')}>
          <div className="flex items-center justify-between mb-4">
            <span className="text-muted-foreground text-sm">{t('documents.create_invoice')}</span>
            <ChevronRight className="w-4 h-4 text-muted-foreground group-hover:text-primary transition-colors" />
          </div>
          <div className="flex items-end gap-1">
            <span className="text-2xl font-bold"><Money cents={0} /></span>
          </div>
        </div>
        <div className="bg-card border border-border rounded-lg p-5 hover:bg-accent cursor-pointer transition-colors group" onClick={() => navigate('/documents/new?type=receipt')}>
          <div className="flex items-center justify-between mb-4">
            <span className="text-muted-foreground text-sm">{t('documents.create_receipt')}</span>
            <ChevronRight className="w-4 h-4 text-muted-foreground group-hover:text-primary transition-colors" />
          </div>
        </div>
      </div>

      {/* Recent Activity */}
      <div className="bg-card border border-border rounded-lg">
        <div className="flex items-center justify-between p-4 border-b border-border">
          <h3 className="font-semibold">{t('dashboard.recent_activity')}</h3>
          <Link to="/documents" className="text-sm text-primary hover:underline">
            View all
          </Link>
        </div>
        {recentItems.length > 0 ? (
          <div className="divide-y divide-border">
            {recentItems.map((item: any) => (
              <div key={item.id} className="p-4 flex items-center justify-between">
                <div className="flex items-center gap-3">
                  <div className="w-8 h-8 rounded-full bg-muted flex items-center justify-center">
                    <Clock className="w-4 h-4 text-muted-foreground" />
                  </div>
                  <div>
                    <p className="text-sm font-medium">{item.label}</p>
                    <p className="text-xs text-muted-foreground">{item.customer} · {item.date}</p>
                  </div>
                </div>
                <div className="flex items-end gap-2">
                  <div>
                    <p className="text-sm font-medium"><Money cents={item.amount} /></p>
                  </div>
                  <StatusPill status={item.status} className="ml-2" />
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="p-8 text-center">
            <p className="text-muted-foreground">{t('dashboard.no_recent_activity')}</p>
          </div>
        )}
      </div>
    </div>
  );
}
          <div className="flex items-end gap-1">
            <span className="text-2xl font-bold"><Money cents={0} /></span>
          </div>
        </div>
        <div className="bg-card border border-border rounded-lg p-5 hover:bg-accent cursor-pointer transition-colors group" onClick={() => navigate('/documents/new?type=quotation')}>
          <div className="flex items-center justify-between mb-4">
            <span className="text-muted-foreground text-sm">{t('documents.create_quote')}</span>
            <ChevronRight className="w-4 h-4 text-muted-foreground group-hover:text-primary transition-colors" />
          </div>
          <div className="flex items-end gap-1">
            <span className="text-2xl font-bold"><Money cents={0} /></span>
          </div>
        </div>
              <p className="text-xs text-muted-foreground">₵0.00 this month</p>
            </div>
            <div className="w-12 h-12 rounded-lg bg-green-100 flex items-center justify-center">
              <Package className="w-6 h-6 text-green-600" />
            </div>
          </div>
        </div>
        </div>