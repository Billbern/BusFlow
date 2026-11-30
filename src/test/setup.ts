import '@testing-library/jest-dom';
import { vi } from 'vitest';

vi.mock('react-i18next', () => ({
  useTranslation: () => (key: string) => {
    const translations: Record<string, string> = {
      'documents.no_documents': 'No documents yet.',
      'documents.create_first': 'Create your first document to get started.',
      'documents.create_document': 'Create Document',
      'customers.no_customers': 'No customers yet.',
      'customers.create_first_customer': 'Add your first customer.',
      'customers.create_customer': 'Add Customer',
      'products.no_products': 'No products yet.',
      'products.create_first_product': 'Add your first product or service.',
      'products.create_product': 'Add Product',
      'common.back': 'Back',
      'common.cancel': 'Cancel',
      'common.save': 'Save',
      'common.view': 'View',
      'common.optional': 'Optional',
      'common.required': 'Required',
    };
    return translations[key] || key;
  },
  useTranslation: () => [
    (key: string) => {
      const translations: Record<string, string> = {
        'documents.no_documents': 'No documents yet.',
        'documents.create_first': 'Create your first document to get started.',
        'documents.create_document': 'Create Document',
        'customers.no_customers': 'No customers yet.',
        'customers.create_first_customer': 'Add your first customer.',
        'customers.create_customer': 'Add Customer',
        'products.no_products': 'No products yet.',
        'products.create_first_product': 'Add your first product or service.',
        'products.create_product': 'Add Product',
        'common.back': 'Back',
        'common.cancel': 'Cancel',
        'common.save': 'Save',
        'common.view': 'View',
        'common.optional': 'Optional',
        'common.required': 'Required',
      };
      return translations[key] || key;
    },
    { i18n: { language: 'en' } },
  ],
  initReactI18next: {
    type: '3rdParty',
    init: () => {},
  },
}));
