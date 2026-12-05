import { expect, test } from '@playwright/test';
import { API_PORT } from '../playwright.config';
import { boot, field, railTo, tree, typeInto } from './flutter';

test('a linked quotation shows its site baseline and checks product suitability', async ({ page, request }) => {
  const api = `http://127.0.0.1:${API_PORT}/api/v1`;
  const headers = { 'X-Dev-User': 'admin@example.com' };
  const customer = '00000000-0000-7000-8000-000000000401';
  const opportunityResponse = await request.post(`${api}/opportunities`, {
    headers,
    data: { title: 'West tower retrofit', customer_id: customer },
  });
  await expect(opportunityResponse).toBeOK();
  const { id: opportunity } = await opportunityResponse.json();

  const item = await request.post(`${api}/opportunities/${opportunity}/baseline/items`, {
    headers,
    data: { type_code: 'clock_dial', name: 'West tower dial', quantity: 1, values: { dial_diameter_mm: 1400 } },
  });
  await expect(item).toBeOK();
  for (const [code, name, max] of [
    ['P2-FITS', 'P2 wide dial drive', '1600'],
    ['P2-SMALL', 'P2 narrow dial drive', '1000'],
  ]) {
    const product = await request.post(`${api}/products`, {
      headers,
      data: { code, name, product_type: 'purchased' },
    });
    await expect(product).toBeOK();
    const { id } = await product.json();
    await expect(await request.put(`${api}/products/${id}/attributes`, {
      headers,
      data: [{ key: 'dial_size_mm', kind: 'range', value: '', value_min: '600', value_max: max, unit: 'mm' }],
    })).toBeOK();
  }
  const created = await request.post(`${api}/quotations`, {
    headers,
    data: { customer_id: customer, opportunity_id: opportunity, lines: [{ product_id: '00000000-0000-7000-8000-000000000301', quantity: '1' }] },
  });
  await expect(created).toBeOK();
  const { number } = await created.json();

  await boot(page);
  await railTo(page, 'Quotations');
  await typeInto(field(page, 'Search'), number);
  await page.getByRole('button', { name: new RegExp(number) }).click();
  await typeInto(field(page, 'Notes'), 'Keep this draft when viewing the site');
  await page.getByRole('button', { name: 'Site baseline' }).click();
  await expect.poll(() => tree(page)).toContain('West tower dial');
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  // Flutter web exposes the editable value after the field regains focus.
  await field(page, 'Notes').click();
  await expect(field(page, 'Notes')).toHaveValue('Keep this draft when viewing the site');

  await typeInto(field(page, 'Add product'), 'P2-');
  await expect(page.getByRole('button', { name: /^P2-FITS.* · Suitable$/i })).toBeVisible();
  await expect(page.getByRole('button', { name: /P2-SMALL.*Not suitable/i })).toBeVisible();
});
