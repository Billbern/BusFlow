import { useAppStore } from '@/lib/store/useAppStore';
import { Menu, Sun, Moon, Monitor, Smartphone, Bell } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/components/ui/utils';
import { useTranslations } from 'react-i18next';

export function Header({ collapsed }: { collapsed: boolean }) {
  const t = useTranslations();
  const { theme, setTheme, setSidebarCollapsed } = useAppStore();

  const isDark = theme === 'dark' || (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);

  return (
    <header className="sticky top-0 z-40 flex h-12 items-center justify-between border-b border-border bg-background/95 backdrop-blur px-4">
      <div className="flex items-center gap-4">
        <Button
          variant="ghost"
          size="icon"
          onClick={() => setSidebarCollapsed(!collapsed)}
          aria-label="Toggle sidebar"
        >
          <Menu className="w-5 h-5" />
        </Button>
        <h1 className="text-sm font-semibold">{t('app.name')}</h1>
      </div>

      <div className="flex items-center gap-2">
        <Button
          variant="ghost"
          size="icon"
          onClick={() => setTheme(isDark ? 'light' : 'dark')}
          aria-label={isDark ? 'Switch to light mode' : 'Switch to dark mode'}
        >
          {isDark ? <Sun className="w-5 h-5" /> : <Moon className="w-5 h-5" />}
        </Button>
        <Button variant="outline" size="sm">
          <Monitor className="w-4 h-4 mr-2" />
          {t('nav.dashboard')}
        </Button>
      </div>
    </header>
  );
}