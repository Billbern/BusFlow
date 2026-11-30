import { test, expect } from '@playwright/test';

test.describe('BusFlow Traceability E2E Tests', () => {
  test('CRITICAL-1: Install to first invoice issued and PDF exported', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    await expect(page).toHaveURL('/dashboard');

    await page.click('text=New Invoice');
    await page.fill('input[name="description"]', 'Consulting services');
    await page.fill('input[name="qty"]', '1');
    await page.fill('input[name="unit_price_cents"]', '5000');
    await page.click('button:has-text("Issue Document")');
    
    await expect(page.getByText('Invoice issued successfully')).toBeVisible();
    await page.click('button:has-text("Download PDF")');
  });

  test('CRITICAL-2: Quote to invoice conversion with payment and auto-receipt', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=New Quote');
    await page.fill('input[name="description"]', 'Project proposal');
    await page.fill('input[name="unit_price_cents"]', '10000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Convert to Invoice');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Record Payment');
    await page.fill('input[name="amount_cents"]', '10000');
    await page.selectOption('select[name="method"]', 'cash');
    await page.click('button:has-text("Post Payment")');
    
    await expect(page.getByText('Receipt created')).toBeVisible();
    await expect(page.getByText('Paid')).toBeVisible();
  });

  test('CRITICAL-3: Payment reversal restores invoice status', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=New Invoice');
    await page.fill('input[name="description"]', 'Service');
    await page.fill('input[name="unit_price_cents"]', '10000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Record Payment');
    await page.fill('input[name="amount_cents"]', '5000');
    await page.selectOption('select[name="method"]', 'cash');
    await page.click('button:has-text("Post Payment")');
    await expect(page.getByText('Partially Paid')).toBeVisible();
    
    await page.click('text=Reverse Payment');
    await page.fill('input[name="reason"]', 'Duplicate entry');
    await page.click('button:has-text("Confirm Reversal")');
    
    await expect(page.getByText('Sent')).toBeVisible();
  });

  test('CRITICAL-4: Stock movement through sale and reversal', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=Add Product');
    await page.fill('input[name="name"]', 'Widget');
    await page.check('input[name="track_stock"]');
    await page.click('button:has-text("Save Product")');
    
    await page.click('text=Stock In');
    await page.selectOption('select[name="product_id"]', 'Widget');
    await page.fill('input[name="qty"]', '100');
    await page.selectOption('select[name="movement_type"]', 'in_purchase');
    await page.click('button:has-text("Record Movement")');
    await expect(page.getByText('100')).toBeVisible();
    
    await page.click('text=New Invoice');
    await page.selectOption('select[name="product_id"]', 'Widget');
    await page.fill('input[name="qty"]', '5');
    await page.click('button:has-text("Issue Document")');
    
    await expect(page.getByText('95')).toBeVisible();
    
    await page.click('text=Reverse Movement');
    await page.click('button:has-text("Confirm Reversal")');
    
    await expect(page.getByText('100')).toBeVisible();
  });

  test('CRITICAL-5: Trace drill through linked entities', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=Add Customer');
    await page.fill('input[name="name"]', 'Acme Corp');
    await page.click('button:has-text("Save Customer")');
    
    await page.click('text=New Invoice');
    await page.selectOption('select[name="customer_id"]', 'Acme Corp');
    await page.fill('input[name="description"]', 'Product A');
    await page.fill('input[name="unit_price_cents"]', '5000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Owed to you');
    await expect(page.getByText('Acme Corp')).toBeVisible();
    await page.click('text=Acme Corp');
    
    await expect(page.getByText('Customer Timeline')).toBeVisible();
    await page.click('text=INV-0001');
    
    await expect(page.getByText('Document Chain')).toBeVisible();
    
    await page.click('text=Product A');
    await expect(page.getByText('Product Trace')).toBeVisible();
  });

  test('CRITICAL-6: Universal search navigates to correct trace', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=New Invoice');
    await page.fill('input[name="description"]', 'Searchable Item');
    await page.fill('input[name="unit_price_cents"]', '3000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Search');
    await page.fill('input[name="q"]', 'INV-0001');
    await expect(page.getByText('INV-0001')).toBeVisible();
    
    await page.click('text=INV-0001');
    await expect(page.getByText('Document Chain')).toBeVisible();
  });

  test('CRITICAL-7: Backup and restore preserves all data', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=New Invoice');
    await page.fill('input[name="description"]', 'Backup test');
    await page.fill('input[name="unit_price_cents"]', '2000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Backup');
    await page.fill('input[name="passphrase"]', 'test-pass-123');
    await page.click('button:has-text("Create Backup")');
    await expect(page.getByText('Backup created successfully')).toBeVisible();
    
    await page.click('text=Restore Backup');
    await page.fill('input[name="archive_path"]', '/tmp/test-backup.appbk');
    await page.fill('input[name="passphrase"]', 'test-pass-123');
    await page.click('button:has-text("Restore Backup")');
    await expect(page.getByText('Backup restored successfully')).toBeVisible();
    
    await page.click('text=Documents');
    await expect(page.getByText('INV-0001')).toBeVisible();
  });

  test('CRITICAL-8: Issued document cannot be edited', async ({ page }) => {
    await page.goto('/setup');
    await page.fill('input[name="name"]', 'Test Business');
    await page.click('button:has-text("Finish Setup")');
    
    await page.click('text=New Invoice');
    await page.fill('input[name="description"]', 'Immutable test');
    await page.fill('input[name="unit_price_cents"]', '1000');
    await page.click('button:has-text("Issue Document")');
    
    await page.click('text=Edit');
    await expect(page.getByText('Cannot edit issued document')).toBeVisible();
    
    await expect(page.getByText('Void Document')).toBeVisible();
  });
});