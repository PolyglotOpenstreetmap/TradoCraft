import { expect, test } from '@playwright/test';
import {
  attachErrorCollector, createTeam, openModule, PNG_1X1, queuedReplies, receiveMail, reloadAndReturn,
  signInAsAdmin, sql, unique,
} from './support';

// Gate: a staff user can find and open tickets, create a ticket, assign it to a team or owner, add an
// internal note, send a customer reply with an attachment, and change or reopen its status. The reply
// reaches the local outbox and the ticket history and attachment are still there after a reload.

test('Helpdesk: find, create, assign, note, reply with attachment, close and reopen, reload', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const tag = Date.now().toString(36);
  const customer = { name: 'Priya Natarajan', address: `priya.${tag}@example.test` };
  const subject = unique('Pump humming');
  const created = unique('Counter display dark');
  const note = unique('Checked the maintenance log');
  const reply = unique('We will send a technician');
  const team = unique('Support team');

  await createTeam(request, team);
  const inbound = await receiveMail(request, customer, subject, 'The pump hums loudly since this morning.');
  const row = (number: string) => page.locator(`[data-target="ticket-row-${number}"]`);
  const search = async (text: string) => {
    await page.locator('[data-target="helpdesk-status-filter"]').selectOption('');
    await page.locator('[data-target="helpdesk-search"]').fill(text);
  };

  await signInAsAdmin(page);
  await openModule(page, 'nav-helpdesk', /\/app\/helpdesk$/);
  await expect(page.locator('[data-target="helpdesk-page"]')).toBeVisible();

  await test.step('find and open a ticket that arrived by e-mail', async () => {
    await search(subject);
    await expect(row(inbound.ticket_number)).toBeVisible();
    await row(inbound.ticket_number).click();
    await expect(page.locator('[data-target="ticket-articles"]')).toContainText('The pump hums loudly');
  });

  await test.step('assign the ticket to a team and an owner', async () => {
    await page.locator('[data-target="ticket-assign-team"]').selectOption({ label: team });
    await page.locator('[data-target="ticket-assign-owner"]').selectOption({ label: 'Admin User' });
    await page.locator('[data-target="ticket-assign-save"]').click();
    await expect(page.locator('[data-target="ticket-team-badge"]')).toContainText(team);
    await expect(page.locator('[data-target="ticket-owner-badge"]')).toContainText('Admin User');
  });

  await test.step('recover separate reply and note drafts after a reload', async () => {
    await page.locator('[data-target="ticket-note-body"]').fill(note);
    await page.locator('[data-target="ticket-reply-body"]').fill(reply);
    await reloadAndReturn(page, 'nav-helpdesk', /\/app\/helpdesk$/);
    await search(subject);
    await row(inbound.ticket_number).click();
    await expect(page.locator('[data-target="ticket-note-body"]')).toHaveValue(note);
    await expect(page.locator('[data-target="ticket-reply-body"]')).toHaveValue(reply);
  });

  await test.step('add an internal note', async () => {
    await page.locator('[data-target="ticket-note-body"]').fill(note);
    await page.locator('[data-target="ticket-note-submit"]').click();
    await expect(page.locator('[data-target="ticket-articles"]')).toContainText(note);
  });

  await test.step('send a customer reply with an attachment', async () => {
    await page.locator('[data-target="ticket-reply-body"]').fill(reply);
    await page.locator('[data-target="ticket-reply-attach"]').setInputFiles({
      name: 'pump-photo.png',
      mimeType: 'image/png',
      buffer: PNG_1X1,
    });
    await expect(page.locator('[data-target="ticket-reply-attachments"]')).toContainText('pump-photo.png');
    await page.locator('[data-target="ticket-send"]').click();
    await expect(page.locator('[data-target="ticket-articles"]')).toContainText(reply);
    await expect(
      page.locator('[data-target="ticket-attachment-download"][data-filename="pump-photo.png"]'),
    ).toBeVisible();
  });

  await test.step('the reply reaches the local outbox', async () => {
    await expect.poll(() => queuedReplies(customer.address, reply)).toBe(1);
  });

  await test.step('close the ticket and reopen it', async () => {
    const status = async () => sql(`select status from helpdesk.tickets where id = '${inbound.ticket_id}'`)[0];
    await page.locator('[data-target="ticket-quick-status"]').selectOption('closed');
    await page.locator('[data-target="ticket-apply-status"]').click();
    await expect.poll(status).toBe('closed');
    await page.locator('[data-target="ticket-quick-status"]').selectOption('open');
    await page.locator('[data-target="ticket-apply-status"]').click();
    await expect.poll(status).toBe('open');
  });

  await test.step('create a ticket from the form', async () => {
    const queue = page.locator('[data-target="helpdesk-back-to-queue"]');
    await queue.click();
    await page.locator('[data-target="helpdesk-create"]').click();
    await page.locator('[data-target="new-ticket-subject"]').fill(created);
    await page.locator('[data-target="new-ticket-body"]').fill('Reported by phone.');
    await page.locator('[data-target="new-ticket-submit"]').click();
    await expect(page.locator('#helpdesk-ticket-title')).toContainText(created);
    await queue.click();
    await search(created);
    await expect(page.locator('[data-target="helpdesk-table"]')).toContainText(created);
  });

  await test.step('history and attachment are still there after a reload', async () => {
    await reloadAndReturn(page, 'nav-helpdesk', /\/app\/helpdesk$/);
    await search(subject);
    await row(inbound.ticket_number).click();
    await expect(page.locator('[data-target="ticket-note-body"]')).toHaveValue('');
    await expect(page.locator('[data-target="ticket-reply-body"]')).toHaveValue('');
    const articles = page.locator('[data-target="ticket-articles"]');
    await expect(articles).toContainText(note);
    await expect(articles).toContainText(reply);
    await expect(
      page.locator('[data-target="ticket-attachment-download"][data-filename="pump-photo.png"]'),
    ).toBeVisible();
  });

  errors.assertClean();
});

test('Helpdesk shows live proofreading marks and applies a suggestion', async ({ page, request }) => {
  const subject = unique('Live proofreading');
  const ticket = await receiveMail(
    request,
    { name: 'Proofreading Customer', address: 'proofreading@example.test' },
    subject,
    'Please check the pump.',
  );
  await page.route('**/api/v1/helpdesk/writing-settings', route =>
    route.fulfill({ json: { proofreading: true, tools: [] } }),
  );
  const requestedTexts: string[] = [];
  await page.route('**/api/v1/helpdesk/proofreading', async route => {
    const { text } = route.request().postDataJSON();
    requestedTexts.push(text);
    await route.fulfill({
      json: {
        matches: text === 'Il es parti.' ? [{
          message: 'Conjugaison erronée.',
          offset: 3,
          length: 2,
          replacements: [{ value: 'est' }],
        }] : [],
      },
    });
  });
  await signInAsAdmin(page);
  await openModule(page, 'nav-helpdesk', /\/app\/helpdesk$/);
  await page.locator('[data-target="helpdesk-status-filter"]').selectOption('');
  await page.locator('[data-target="helpdesk-search"]').fill(subject);
  await page.locator(`[data-target="ticket-row-${ticket.ticket_number}"]`).click();

  const reply = page.locator('[data-target="ticket-reply-body"]');
  await reply.fill('Il es parti.');
  await expect(page.locator('.tc-proofreading-mirror span')).toHaveText('es');
  await expect(page.locator('.tc-proofreading-mirror span')).toHaveCSS('text-decoration-style', 'wavy');
  expect(requestedTexts).toEqual(['Il es parti.']);
  await page.getByRole('button', { name: 'est', exact: true }).click();
  await expect(reply).toHaveValue('Il est parti.');
  await expect(page.locator('.tc-proofreading-mirror span')).toHaveCount(0);
});
