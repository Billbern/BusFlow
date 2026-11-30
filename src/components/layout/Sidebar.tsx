import { useNavigate } from 'react-router-dom';
import { useAppStore } from '@/lib/store/useAppStore';
import {
  LayoutDashboard,
  FileText,
  Users,
  Package,
  CreditCard,
  Search,
  Settings,
  Save,
  LogOut,
  ChevronLeft,
  ChevronRight,
} from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/components/ui/utils';
import { useTranslation } from 'react-i18next';

const navItems = [
  { id: 'dashboard', label: 'nav.dashboard', icon: LayoutDashboard, route: '/' },
  { id: 'documents', label: 'nav.documents', icon: FileText, route: '/documents' },
  { id: 'customers', label: 'nav.customers', icon: Users, route: '/customers' },
  { id: 'products', label: 'nav.products', icon: Package, route: '/products' },
  { id: 'payments', label: 'nav.payments', icon: CreditCard, route: '/payments' },
  { id: 'search', label: 'nav.search', icon: Search, route: '/search' },
  { id: 'settings', label: 'nav.settings', icon: Settings, route: '/settings' },
  { id: 'backup', label: 'nav.backup', icon: Save, route: '/backup' },
];

export function Sidebar({ collapsed }: { collapsed: boolean }) {
  const [t] = useTranslation();
  const navigate = useNavigate();
  const { setSidebarCollapsed } = useAppStore();

  return (
    <aside
      className={cn(
        'fixed inset-y-0 left-0 z-50 flex flex-col border-r border-border bg-background transition-all duration-300',
        collapsed ? 'w-16' : 'w-64'
      )}
    >
      <div className="flex items-center justify-between h-12 px-4 border-b border-border">
        {collapsed ? (
          <Button
            variant="ghost"
            size="icon"
            onClick={() => setSidebarCollapsed(false)}
            aria-label="Expand sidebar"
          >
            <ChevronRight className="w-5 h-5" />
          </Button>
        ) : (
          <div className="flex items-center gap-2">
            <div className="h-8 w-8 rounded-md bg-primary flex items-center justify-center">
              <span className="text-xs font-bold text-primary-foreground">B</span>
            </div>
            <span className="font-semibold tracking-tight">{t('app.name')}</span>
          </div>
        )}
        <Button
          variant="ghost"
          size="icon"
          onClick={() => setSidebarCollapsed(true)}
          aria-label="Collapse sidebar"
          className="!w-10 !h-10"
        >
          <ChevronLeft className="w-5 h-5" />
        </Button>
      </div>

      <nav className="flex-1 overflow-y-auto p-3 space-y-1">
        {navItems.map((item) => {
          const Icon = item.icon;
          return (
            <Button
              key={item.id}
              onClick={() => navigate(item.route)}
              variant="ghost"
              className={cn(
                'w-full flex items-center justify-between text-sm transition-colors',
                collapsed && 'justify-center px-2'
              )}
            >
              <div className={cn('flex items-center gap-3', collapsed && 'justify-center')}>
                <Icon className="w-5 h-5" />
                {!collapsed && <span>{t(item.label)}</span>}
              </div>
            </Button>
          );
        })}
      </nav>

      <div className="p-3 border-t border-border">
        <Button
          onClick={() => navigate('/logout')}
          variant="ghost"
          className={cn('w-full text-sm', collapsed && 'justify-center px-2')}
        >
          <div className={cn('flex items-center gap-3', collapsed && 'justify-center')}>
            <LogOut className="w-5 h-5" />
            {!collapsed && <span>{t('nav.logout')}</span>}
          </div>
        </Button>
      </div>
    </aside>
  );
}
