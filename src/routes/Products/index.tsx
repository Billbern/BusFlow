import React from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useProducts } from '@/lib/query/hooks';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Search, Package, Box } from 'lucide-react';
import { ProductsEmpty } from '@/components/common/EmptyState';
import { useTranslations } from 'react-i18next';

export function ProductsList() {
  const t = useTranslations();
  const navigate = useNavigate();
  const { data: products } = useProducts();
  const [search, setSearch] = React.useState('');

  const filtered = (products?.data || []).filter((p: any) =>
    p.name.toLowerCase().includes(search.toLowerCase()) ||
    (p.sku || '').toLowerCase().includes(search.toLowerCase())
  );

  return (
    <div className="space-y-6">
      <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">{t('products.title')}</h1>
          <p className="text-muted-foreground">{t('products.subtitle')}</p>
        </div>
        <Button onClick={() => navigate('/products/new')}>
          <Box className="w-4 h-4 mr-2" /> {t('products.create_product')}
        </Button>
      </div>

      <div className="relative">
        <Search className="absolute left-3 top-3 h-4 w-4 text-muted-foreground" />
        <Input
          placeholder={t('products.search_placeholder')}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="pl-10"
        />
      </div>

      {filtered.length === 0 ? (
        <ProductsEmpty onCreate={() => navigate('/products/new')} />
      ) : (
        <div className="bg-card border border-border rounded-lg overflow-hidden">
          <table className="w-full text-left">
            <thead>
              <tr className="bg-muted/50 text-sm text-muted-foreground border-b border-border">
                <th className="p-4">{t('products.name')}</th>
                <th className="p-4">{t('products.sku')}</th>
                <th className="p-4 text-right">{t('products.price')}</th>
                <th className="p-4 text-center">{t('products.stock')}</th>
                <th className="p-4">{t('common.status')}</th>
                <th className="p-4">{t('common.actions')}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {filtered.map((p: any) => (
                <tr key={p.id} className="hover:bg-accent/50 transition-colors group cursor-pointer" onClick={() => navigate(`/products/${p.id}/trace`)}>
                  <td className="p-4 font-medium">{p.name}</td>
                  <td className="p-4 text-sm text-muted-foreground font-mono">{p.sku || '-'}</td>
                  <td className="p-4 text-right"><Money cents={p.default_price_cents} /></td>
                  <td className="p-4 text-center">
                    <span className={`px-2 py-1 rounded text-xs font-medium ${p.track_stock ? 'bg-blue-100 text-blue-700' : 'bg-gray-100 text-gray-700'}`}>
                      {p.track_stock ? p.stock_qty : '-'}
                    </span>
                  </td>
                  <td className="p-4">
                    <span className={`inline-flex items-center rounded-md px-2 py-1 text-xs font-medium ${p.is_active ? 'bg-green-100 text-green-700' : 'bg-gray-100 text-gray-700'}`}>
                      {p.is_active ? t('products.active') : t('products.inactive')}
                    </span>
                  </td>
                  <td className="p-4">
                    <Link to={`/products/${p.id}/trace`} className="text-sm text-primary hover:underline">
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