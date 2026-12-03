import { ErrorBoundary as ReactErrorBoundary } from 'react-error-boundary';
import { useTranslation } from 'react-i18next';

export function ErrorBoundary({ children }: { children: React.ReactNode }) {
  const [t] = useTranslation();

  return (
    <ReactErrorBoundary
      FallbackComponent={({ error }: { error: Error }) => (
        <div className="flex h-screen w-screen flex-col items-center justify-center p-6 text-center">
          <h2 className="text-xl font-bold text-destructive">{t('common.error')}</h2>
          <p className="mt-4 text-muted-foreground">
            {error?.message || 'An unexpected error occurred'}
          </p>
          <button
            onClick={() => window.location.reload()}
            className="mt-6 px-4 py-2 bg-primary text-primary-foreground rounded-md hover:bg-primary/90"
          >
            {t('common.try_again')}
          </button>
        </div>
      )}
    >
      {children}
    </ReactErrorBoundary>
  );
}

export default ErrorBoundary;
