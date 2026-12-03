import React from 'react';
import { Routes, Route, Navigate } from 'react-router-dom';
import { AppShell } from '@/components/layout/AppShell';
import { ToastProvider } from '@/components/ui/toaster';
import { ErrorBoundary } from '@/components/ui/error-boundary';

// Lazy-loaded route components
const Dashboard = React.lazy(() => import('@/routes/Dashboard').then((m) => ({ default: m.Dashboard })));
const DocumentsList = React.lazy(() => import('@/routes/Documents').then((m) => ({ default: m.DocumentsList })));
const DocumentNew = React.lazy(() => import('@/routes/Documents/New').then((m) => ({ default: m.DocumentNew })));
const DocumentView = React.lazy(() => import('@/routes/Documents/View').then((m) => ({ default: m.DocumentView })));
const CustomersList = React.lazy(() => import('@/routes/Customers').then((m) => ({ default: m.CustomersList })));
const CustomerNew = React.lazy(() => import('@/routes/Customers/New').then((m) => ({ default: m.CustomerNew })));
const CustomerTimeline = React.lazy(() => import('@/routes/Customers/Timeline').then((m) => ({ default: m.CustomerTimeline })));
const ProductsList = React.lazy(() => import('@/routes/Products').then((m) => ({ default: m.ProductsList })));
const ProductNew = React.lazy(() => import('@/routes/Products/New').then((m) => ({ default: m.ProductNew })));
const ProductTrace = React.lazy(() => import('@/routes/Products/Trace').then((m) => ({ default: m.ProductTrace })));
const PaymentsNew = React.lazy(() => import('@/routes/Payments/New').then((m) => ({ default: m.PaymentsNew })));
const SearchPage = React.lazy(() => import('@/routes/Search').then((m) => ({ default: m.SearchPage })));
const SetupPage = React.lazy(() => import('@/routes/Setup').then((m) => ({ default: m.SetupPage })));
const SettingsPage = React.lazy(() => import('@/routes/Settings').then((m) => ({ default: m.SettingsPage })));
const BackupPage = React.lazy(() => import('@/routes/Backup').then((m) => ({ default: m.BackupPage })));

function App() {
  return (
    <ToastProvider>
      <ErrorBoundary>
        <Routes>
          <Route path="/" element={<AppShell />}>
            <Route index element={<Navigate to="/dashboard" replace />} />
            <Route path="dashboard" element={<Dashboard />} />
            <Route path="documents" element={<DocumentsList />} />
            <Route path="documents/new" element={<DocumentNew />} />
            <Route path="documents/:id" element={<DocumentView />} />
            <Route path="customers" element={<CustomersList />} />
            <Route path="customers/new" element={<CustomerNew />} />
            <Route path="customers/:id" element={<CustomerTimeline />} />
            <Route path="products" element={<ProductsList />} />
            <Route path="products/new" element={<ProductNew />} />
            <Route path="products/:id/trace" element={<ProductTrace />} />
            <Route path="payments/new" element={<PaymentsNew />} />
            <Route path="search" element={<SearchPage />} />
            <Route path="setup" element={<SetupPage />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="backup" element={<BackupPage />} />
          </Route>
        </Routes>
      </ErrorBoundary>
    </ToastProvider>
  );
}

export default App;
