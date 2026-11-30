import React from 'react';
import { useSearchParams } from 'react-router-dom';
import { useSearch } from '@/lib/query/hooks';
import { Input } from '@/components/ui/input';
import { Search, FileText, Users, Package } from 'lucide-react';
import { Link } from 'react-router-dom';
import { useTranslations } from 'react-i18next';

export function SearchPage() {
  const t = useTranslations();
  const [searchParams] = useSearchParams();
  const q = searchParams.get('q') || '';
  const { data: results } = useSearch(q, 50);

  const docs = results?.data?.filter((r: any) => r.kind === 'document') || [];
  const customers = results?.data?.filter((r: any) => r.kind === 'customer') || [];
  const products = results?.data?.filter((r: any) => r.kind === 'product') || [];

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">{t('search.title')}</h1>
      </div>

      <div className="relative">
        <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-muted-foreground" />
        <Input
          placeholder={t('search.placeholder')}
          value={q}
          className="pl-12 text-lg"
        />
      </div>

      {!q && (
        <div className="text-center py-12">
          <Search className="w-16 h-16 text-muted-foreground mx-auto mb-4" />
          <p className="text-muted-foreground">{t('search.try_different')}</p>
        </div>
      )}

      {q && results?.data?.length === 0 && (
        <div className="text-center py-8">
          <p className="text-muted-foreground">{t('search.no_results')}</p>
        </div>
      )}

      {q && docs.length > 0 && (
        <div className="bg-card border border-border rounded-lg overflow-hidden">
          <div className="p-3 border-b border-border font-semibold">{t('search.documents')}</div>
          <div className="divide-y divide-border">
            {docs.map((d: any) => (
              <div key={d.id} className="p-3 flex items-center justify-between group hover:bg-accent/50 cursor-pointer" onClick={() => {}}>
                <div>
                  <p className="font-medium">{d.doc_no}</p>
                  <p className="text-xs text-muted-foreground capitalize">{d.subtitle || d.kind}</p>
                </div>
                <span className="text-sm text-muted-foreground">{d.status}</span>
              </div>
            ))}
          </div>
        </div>
      )}

      {q && customers.length > 0 && (
        <div className="bg-card border border-border rounded-lg overflow-hidden mt-4">
          <div className="p-3 border-b border-border font-semibold">{t('search.customers')}</div>
          <div className="divide-y divide-border">
            {customers.map((c: any) => (
              <Link key={c.id} to={`/customers/${c.id}`} className="p-3 block hover:bg-accent/50">
                <p className="font-medium">{c.label}</p>
              </Link>
            ))}
          </div>
        </div>
      )}

      {q && products.length > 0 && (
        <div className="bg-card border border-border rounded-lg overflow-hidden mt-4">
          <div class="p-3 border-b border-border font-semibold">{t('search.products')}</div>
          <div className="divide-y divide-border">
            {products.map((p: any) => (
              <Link key={p.id} to={`/products/${p.id}/trace`} className="p-3 block hover:bg-accent/50">
                <p className="font-medium">{p.label}</p>
              </Link>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}