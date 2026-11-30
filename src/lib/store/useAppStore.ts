import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';

interface AppState {
  theme: 'light' | 'dark' | 'system';
  sidebarCollapsed: boolean;
  currentBusinessId: string | null;
  setupComplete: boolean;
  setTheme: (theme: 'light' | 'dark' | 'system') => void;
  setSidebarCollapsed: (collapsed: boolean) => void;
  setCurrentBusinessId: (id: string | null) => void;
  setSetupComplete: (complete: boolean) => void;
}

export const useAppStore = create<AppState>()(
  persist(
    (set) => ({
      theme: 'dark',
      sidebarCollapsed: false,
      currentBusinessId: null,
      setupComplete: false,
      setTheme: (theme) => set({ theme }),
      setSidebarCollapsed: (collapsed) => set({ sidebarCollapsed: collapsed }),
      setCurrentBusinessId: (id) => set({ currentBusinessId: id }),
      setSetupComplete: (complete) => set({ setupComplete: complete }),
    }),
    {
      name: 'busflow-app-store',
      storage: createJSONStorage(() => localStorage),
    }
  )
);