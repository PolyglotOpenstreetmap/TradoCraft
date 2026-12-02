import { expect, test } from '@playwright/test';
import { attachErrorCollector, unique } from './support';

// Gate: a phone system (3CX "Open Contact in Custom CRM") opens /app/helpdesk/incoming-call with the
// caller's number in a browser that is not signed in. The agent signs in, lands on the caller's
// context again with the number intact, and can start a ticket without retyping anything. The session
// is remembered, so a later pop opens straight away. Seed data: Luc Claes (Beta Industrie) has
// +32 478 00 00 44.

const CALL_URL = '/app/helpdesk/incoming-call?phoneNumber=%2B32478000044';

test('Incoming call: signed-out pop -> sign in -> caller found -> start ticket; later pop needs no sign-in', async ({
  page,
}) => {
  const errors = attachErrorCollector(page);
  const subject = unique('Pump is noisy');

  // The pop opens signed out: the agent is sent to sign in and brought back with the number.
  await page.goto(CALL_URL);
  await expect(page.locator('[data-target="login-form"]')).toBeVisible();
  await expect(page).toHaveURL(/\/app\/login\?next=/);
  await page.locator('[data-target="login-dev-user"]').fill('admin@example.com');
  await page.locator('[data-target="login-submit"]').click();

  await expect(page.locator('[data-target="incoming-call-number"]')).toHaveText('+32478000044');
  await expect(page.locator('[data-target="incoming-call-match"]')).toContainText('Luc Claes');
  await expect(page.locator('[data-target="incoming-call-account"]')).toContainText('Signed in as');

  // The session is remembered: opening the pop again does not ask to sign in.
  await page.goto(CALL_URL);
  await expect(page.locator('[data-target="incoming-call-match"]')).toContainText('Luc Claes');
  await expect(page.locator('[data-target="login-form"]')).toHaveCount(0);

  // The agent decides what the call is about and starts a ticket for the caller.
  await page.locator('[data-target="incoming-call-summary"]').fill(`${subject}\nWants a technician this week.`);
  await page.locator('[data-target="incoming-call-category"]').selectOption('service');
  await page.locator('[data-target="incoming-call-start"]').click();
  await expect(page).toHaveURL(/\/app\/helpdesk\/[0-9a-f-]{36}$/);

  // The new ticket is now among the caller's open tickets.
  await page.goto(CALL_URL);
  await expect(page.locator('[data-target="incoming-call-open-ticket"]').filter({ hasText: subject })).toBeVisible();

  errors.assertClean();
});

test('Incoming call: a withheld number can still start a ticket', async ({ page }) => {
  // The server answers 422 for a number it cannot read, and the browser logs every failed request as a
  // console error; that is expected here, so the usual clean-console check is left out.
  await page.goto('/app/login');
  await page.locator('[data-target="login-dev-user"]').fill('admin@example.com');
  await page.locator('[data-target="login-submit"]').click();
  await expect(page.locator('[data-target="active-user"]')).toBeVisible();

  await page.goto('/app/helpdesk/incoming-call?phoneNumber=anonymous');
  await expect(page.locator('[data-target="incoming-call-unknown"]')).toBeVisible();
  await expect(page.locator('[data-target="incoming-call-new-ticket"]')).toBeVisible();
});

test('Incoming call: a plus the phone system leaves unencoded in the link is kept', async ({ page }) => {
  await page.goto('/app/login');
  await page.locator('[data-target="login-dev-user"]').fill('admin@example.com');
  await page.locator('[data-target="login-submit"]').click();
  await expect(page.locator('[data-target="active-user"]')).toBeVisible();

  // A query string reads a literal + as a space; the page must put the + back.
  await page.goto('/app/helpdesk/incoming-call?phoneNumber=+32478000044');
  await expect(page.locator('[data-target="incoming-call-number"]')).toHaveText('+32478000044');
  await expect(page.locator('[data-target="incoming-call-match"]')).toContainText('Luc Claes');
});

test('Incoming call: a link that tries to leave the app is not followed after sign-in', async ({ page }) => {
  await page.goto('/app/login?next=https%3A%2F%2Fevil.example%2F');
  await page.locator('[data-target="login-dev-user"]').fill('admin@example.com');
  await page.locator('[data-target="login-submit"]').click();
  await expect(page.locator('[data-target="active-user"]')).toBeVisible();
  await expect(page).toHaveURL(/\/app\/home$/);
});
