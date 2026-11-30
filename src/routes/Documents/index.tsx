import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useDocuments } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Search, CreditCard, FileText } from 'lucide-react';
import { Money } from '@/components/common/Money';
import { StatusPill } from '@/components/common/StatusPill';
import { DocumentsEmpty } from '@/components/common/EmptyState';
import { useTranslations } from 'react-i18next';

export function DocumentsList() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { data: documents } = useDocuments();
  const [search, setSearch] = React.useState('');

  const filtered = (documents?.data || []).filter((d: any) =>
    d.doc_no.toLowerCase().includes(search.toLowerCase()) ||
    (d.customer_name || '').toLowerCase().includes(search.toLowerCase())
  );

  return (
    <div className="space-y-6">
      <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">{t('documents.title')}</h1>
          <p className="text-muted-foreground">{t('documents.subtitle')}</p>
        </div>
        <div className="flex gap-2">
          <Button onClick={() => navigate('/documents/new?type=invoice')}>
            <CreditCard className="w-4 h-4 mr-2" /> {t('documents.create_invoice')}
          </Button>
          <Button variant="outline" onClick={() => navigate('/documents/new?type=quotation')}>
            <FileText className="w-4 h-4 mr-2" /> {t('documents.create_quote')}
          </Button>
        </div>
      </div>

      <div className="relative">
        <Search className="absolute left-3 top-3 h-4 w-4 text-muted-foreground" />
        <Input
          placeholder={t('documents.search_placeholder')}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="pl-10"
        />
      </div>

      {filtered.length === 0 ? (
        <DocumentsEmpty onCreate={() => navigate('/documents/new?type=invoice')} />
      ) : (
        <div className="bg-card border border-border rounded-lg overflow-hidden">
          <table className="w-full text-left">
            <thead>
              <tr className="bg-muted/50 text-sm text-muted-foreground border-b border-border">
                <th className="p-4">{t('documents.doc_no')}</th>
                <th className="p-4">{t('documents.type')}</th>
                <th className="p-4">{t('documents.customer')}</th>
                <th className="p-4">{t('documents.date')}</th>
                <th className="p-4 text-right">{t('documents.total')}</th>
                <th className="p-4 text-right">{t('documents.paid')}</th>
                <th className="p-4 text-right">{t('documents.outstanding')}</th>
                <th className="p-4">{t('documents.status')}</th>
                <th className="p-4">{t('common.actions')}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {filtered.map((doc: any) => (
                <tr key={doc.id} className="hover:bg-accent/50 transition-colors group cursor-pointer" onClick={() => navigate(`/documents/${doc.id}`)}>
                  <td className="p-4 font-mono text-sm">{doc.doc_no}</td>
                  <td className="p-4 text-sm capitalize">{doc.doc_type}</td>
                  <td className="p-4 text-sm">{doc.customer_name || 'Walk-in'}</td>
                  <td className="p-4 text-sm text-muted-foreground">{doc.issue_date}</td>
                  <td className="p-4 text-sm text-right font-medium"><Money cents={doc.total_cents} /></td>
                  <td className="p-4 text-sm text-right text-muted-foreground"><Money cents={doc.amount_paid_cents} /></td>
                  <td className="p-4 text-sm text-right font-medium text-destructive"><Money cents={doc.outstanding_cents} /></td>
                  <td className="p-4"><StatusPill status={doc.status} /></td>
                  <td className="p-4">
                    <Link to={`/documents/${doc.id}`} className="text-sm text-primary hover:underline">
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