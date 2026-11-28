import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

test('activate a configurator draft, evaluate inputs, save and quote', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const name = unique('Configurator verification');
  // This pair from the development seed has a valid price in the customer's zone.
  const productCode = 'MOT-055';
  const modelCode = unique('CFG').replace(' ', '-');
  const customers = await request.get(`${api}/customers?code=C0001&limit=1`, { headers: asAdmin });
  expect(customers.ok(), await customers.text()).toBeTruthy();
  const { items: [customer] } = await customers.json();
  const created = await request.post(`${api}/configurator/models`, {
    headers: asAdmin,
    data: {
      code: modelCode, name,
      definition: {
        name,
        project: { fields: [{ name: 'units', label: 'Units', type: 'integer', default: 1 }] },
        outputs: [{ id: 'product', code_template: productCode, quantity: 'units' }],
      },
    },
  });
  expect(created.ok(), await created.text()).toBeTruthy();
  const { revisions: [{ id: revision }] } = await created.json();

  await signInAsAdmin(page);
  await openModule(page, 'nav-admin', /\/app\/admin(?:\/[^/]+)?$/);
  await page.getByRole('link', { name: 'Configurator builder' }).click();
  await page.getByRole('link', { name, exact: true }).click();
  await page.getByRole('link', { name: '1', exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/configurator/builder/revisions/${revision}$`));
  await page.getByRole('button', { name: 'Formulas', exact: true }).click();
  await page.getByRole('textbox', { name: 'Computed value name' }).fill('double_units');
  await page.getByRole('textbox', { name: 'Formula', exact: true }).fill('units * 2');
  await page.getByRole('button', { name: 'Check formula' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Valid formula' })).toBeVisible();
  await page.getByRole('button', { name: 'Apply formula' }).click();
  await page.getByRole('button', { name: 'Save revision' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Revision saved' })).toBeVisible();
  await page.getByRole('button', { name: 'Activate revision' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Revision activated' })).toBeVisible();

  await openModule(page, 'nav-configurator', /\/app\/configurator$/);
  await page.getByRole('combobox', { name: 'Model', exact: true }).selectOption({ label: name });
  await page.getByRole('spinbutton', { name: 'Units' }).fill('3');
  const line = page.getByRole('row').filter({ hasText: productCode });
  await expect(line.getByRole('cell', { name: '3', exact: true })).toBeVisible();
  await expect(page.getByText('double_units', { exact: true })).toBeVisible();
  await page.getByRole('combobox', { name: 'Customer' }).fill(customer.name);
  await page.getByRole('option', { name: new RegExp(customer.code) }).click();
  await page.getByRole('button', { name: 'Save configuration' }).click();
  await expect.poll(() => new URL(page.url()).pathname).toMatch(/^\/app\/configurator\/configurations\/[a-f0-9-]+$/);
  await expect(page.getByRole('spinbutton', { name: 'Units' })).toHaveValue('3');
  await page.getByRole('button', { name: 'Convert to quotation' }).click();
  await page.getByRole('dialog', { name: 'Convert to quotation' }).getByRole('button', {
    name: 'Create quotation',
  }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Quotation saved' })).toBeVisible();
  await expect(page.locator('main a[href*="/quotations/"]')).toBeVisible();
  errors.assertClean();
});
