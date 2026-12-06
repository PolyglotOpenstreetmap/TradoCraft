import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

// Supplier calendar in the Leptos web UI, against the real API and the dev seed: order days (with the
// validation for an empty selection) and closures (with the validation for an end before the start),
// persisted across a reload.

test('Supplier calendar: edit order days, add and delete a closure', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const name = unique('E2E Calendar Supplier');

  const created = await request.post(`${api}/suppliers`, { headers: asAdmin, data: { name, country: 'BE' } });
  expect(created.ok(), await created.text()).toBeTruthy();
  const supplier = (await created.json()) as { id: string };

  const openCalendar = async () => {
    await openModule(page, 'nav-purchasing', /\/app\/purchasing$/);
    await page.locator('[data-target="suppliers-search"]').fill(name);
    await page.locator('[data-target="suppliers-table"] tr', { hasText: name }).first().click();
    await expect(page.locator('[data-target="supplier-detail-drawer"]')).toBeVisible();
    await page.locator('[data-target="supplier-tab-calendar"]').click();
    await expect(page.locator('[data-target="supplier-order-days-form"]')).toBeVisible();
  };
  const day = (n: number) => page.locator(`[data-target="supplier-order-day-${n}"]`);
  const closureRows = () => page.locator('[data-target="supplier-closures-table"] tbody tr');

  await signInAsAdmin(page);
  await openCalendar();

  await test.step('the default order days are Monday to Friday', async () => {
    for (const n of [1, 2, 3, 4, 5]) await expect(day(n)).toBeChecked();
    for (const n of [6, 7]) await expect(day(n)).not.toBeChecked();
    await expect(page.locator('[data-target="supplier-closures-empty"]')).toBeVisible();
  });

  await test.step('an empty selection is refused', async () => {
    for (const n of [1, 2, 3, 4, 5]) await day(n).uncheck();
    await page.locator('[data-target="supplier-order-days-save"]').click();
    await expect(page.locator('[data-target="supplier-calendar-error"]')).toContainText('at least one order day');
  });

  await test.step('save Tuesday and Thursday', async () => {
    await day(2).check();
    await day(4).check();
    await page.locator('[data-target="supplier-order-days-save"]').click();
    await expect(page.locator('[data-target="supplier-calendar-notice"]')).toHaveText('Order days saved.');
    const res = await request.get(`${api}/suppliers/${supplier.id}`, { headers: asAdmin });
    expect((await res.json()).order_weekdays).toEqual([2, 4]);
  });

  await test.step('an end date before the start date is refused', async () => {
    await page.locator('[data-target="supplier-closure-from"]').fill('2031-08-10');
    await page.locator('[data-target="supplier-closure-to"]').fill('2031-08-01');
    await page.locator('[data-target="supplier-closure-add"]').click();
    await expect(page.locator('[data-target="supplier-calendar-error"]')).toContainText('before the start');
    await expect(closureRows()).toHaveCount(0);
  });

  await test.step('add a closure', async () => {
    await page.locator('[data-target="supplier-closure-to"]').fill('2031-08-15');
    await page.locator('[data-target="supplier-closure-reason"]').fill('Summer shutdown');
    await page.locator('[data-target="supplier-closure-add"]').click();
    await expect(page.locator('[data-target="supplier-calendar-notice"]')).toHaveText('Closure added.');
    await expect(closureRows()).toHaveCount(1);
    await expect(closureRows().first()).toContainText('2031-08-10');
    await expect(closureRows().first()).toContainText('2031-08-15');
    await expect(closureRows().first()).toContainText('Summer shutdown');
  });

  await test.step('order days and the closure survive a reload', async () => {
    await page.reload();
    await expect(page.locator('.tc-shell')).toBeVisible();
    await signInAsAdmin(page);
    await openCalendar();
    await expect(day(2)).toBeChecked();
    await expect(day(4)).toBeChecked();
    await expect(day(1)).not.toBeChecked();
    await expect(closureRows()).toHaveCount(1);
  });

  await test.step('delete the closure', async () => {
    await closureRows().first().locator('[data-target^="supplier-closure-delete-"]').click();
    await expect(closureRows()).toHaveCount(0);
    await expect(page.locator('[data-target="supplier-closures-empty"]')).toBeVisible();
    const res = await request.get(`${api}/suppliers/${supplier.id}/closures`, { headers: asAdmin });
    expect(await res.json()).toEqual([]);
  });

  errors.assertClean();
});
