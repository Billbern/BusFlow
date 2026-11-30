import { Outlet } from 'react-router-dom';
import { Sidebar } from './Sidebar';
import { Header } from './Header';
import { useAppStore } from '@/lib/store/useAppStore';
import { cn } from '@/components/ui/utils';

export function AppShell() {
  const { sidebarCollapsed } = useAppStore();

  return (
    <div className="flex h-screen w-screen bg-background overflow-hidden">
      <Sidebar collapsed={sidebarCollapsed} />
      <div className={cn('flex-1 flex flex-col overflow-hidden', sidebarCollapsed ? 'pl-16' : 'pl-64')}>
        <Header collapsed={sidebarCollapsed} />
        <main className="flex-1 overflow-y-auto p-4">
          <Outlet />
        </main>
      </div>
    </div>
  );
}