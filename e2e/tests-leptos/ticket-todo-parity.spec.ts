import { expect, test } from '@playwright/test';
import { openModule, receiveMail, signInAsAdmin, unique } from './support';

test('Helpdesk ticket checklist progress and linked To-do handover', async ({ page, request, browser }) => {
  const subject = unique('Checklist and handover');
  const taskTitle = unique('Follow up with customer');
  const subtaskTitle = unique('Confirm contact details');
  const ticket = await receiveMail(
    request,
    { name: 'E2E Customer', address: 'ticket-parity@example.test' },
    subject,
    'Please follow up.',
  );
  const otherSubject = unique('Separate checklist');
  const otherTicket = await receiveMail(
    request,
    { name: 'E2E Customer', address: 'ticket-parity@example.test' },
    otherSubject,
    'This is a separate request.',
  );
  const row = page.locator(`[data-target="ticket-row-${ticket.ticket_number}"]`);
  const progress = '[data-target="ticket-checklist-progress"]';
  const task = (view: typeof page) => view.locator('[data-target^="todo-item-"]').filter({ hasText: taskTitle });

  await signInAsAdmin(page);
  await openModule(page, 'nav-helpdesk', /\/app\/helpdesk$/);
  await page.locator('[data-target="helpdesk-status-filter"]').selectOption('');
  await page.locator('[data-target="helpdesk-search"]').fill(subject);
  await row.click();

  await expect(page.locator('[data-target="helpdesk-queue"]')).toBeHidden();
  const drawer = page.locator('[data-target="ticket-details"]');
  const checklist = drawer.locator('[data-target="ticket-checklist"]');
  await checklist.getByRole('textbox', { name: 'New checklist item' }).fill('Confirm serial number');
  await checklist.getByRole('button', { name: 'Add item', exact: true }).click();
  await expect(checklist.locator(progress)).toHaveText('Checklist: 0/1');
  await checklist.getByRole('checkbox', { name: 'Confirm serial number' }).click();
  await expect(checklist.locator(progress)).toHaveText('Checklist: 1/1');
  await expect(row.locator(progress)).toHaveText('Checklist: 1/1');
  const newItem = checklist.getByRole('textbox', { name: 'New checklist item' });
  const editor = checklist.getByRole('textbox', { name: 'Checklist item', exact: true });
  await newItem.fill('Unsubmitted checklist item');
  await checklist.getByRole('button', { name: 'Edit', exact: true }).click();
  await editor.fill('Unsubmitted description edit');
  await page.locator('[data-target="helpdesk-back-to-queue"]').click();
  await expect(drawer).toBeHidden();
  await expect(page.locator('[data-target="helpdesk-search"]')).toHaveValue(subject);
  const boardToggle = page.locator('[data-target="helpdesk-board-toggle"]');
  await boardToggle.click();
  await expect(page.locator(`[data-target="kanban-card-${ticket.ticket_number}"]`).locator(progress))
    .toHaveText('Checklist: 1/1');
  await boardToggle.click();
  await page.locator('[data-target="helpdesk-search"]').fill(otherSubject);
  await page.locator(`[data-target="ticket-row-${otherTicket.ticket_number}"]`).click();
  await expect(newItem).toHaveValue('');
  await expect(editor).toHaveCount(0);
  await page.locator('[data-target="ticket-detail-tabs"]').getByRole('button', { name: new RegExp(ticket.ticket_number) }).click();

  await expect(newItem).toHaveValue('Unsubmitted checklist item');
  await expect(editor).toHaveValue('Unsubmitted description edit');

  await drawer.locator('[data-target="object-todos-button"]').click();
  const modal = page.locator('[data-target="object-todos-modal"]');
  await modal.locator('[data-target="object-todos-add-input"]').fill(taskTitle);
  await modal.locator('[data-target="object-todos-add-submit"]').click();
  await expect(modal.locator('[data-target="object-todos-list"]')).toContainText(taskTitle);
  await modal.locator('[data-target="object-todos-modal-close"]').click();
  await openModule(page, 'nav-todo', /\/app\/todo$/);

  await expect(task(page).locator('[data-target^="todo-link-"]')).toContainText(ticket.ticket_number);
  await task(page).getByRole('button', { name: '+ Sub-item', exact: true }).click();
  await task(page).getByPlaceholder('Add a sub-item...').fill(subtaskTitle);
  await task(page).getByRole('button', { name: 'Add', exact: true }).click();
  await expect(page.getByText(subtaskTitle, { exact: true })).toBeVisible();

  await task(page).getByRole('button', { name: 'Edit', exact: true }).click();
  const assignee = () => task(page).getByRole('combobox', { name: 'Assignee' });
  await assignee().selectOption({ label: 'Sales User (sales@example.com)' });
  await task(page).getByRole('button', { name: 'Save', exact: true }).click();
  await expect(task(page)).toHaveCount(0);
  await page.getByRole('combobox', { name: 'Task list' }).selectOption('assigned');
  await expect(task(page)).toContainText('Sales User');

  const colleague = await browser.newPage();
  try {
    const base = new URL(page.url()).origin;
    await colleague.goto(`${base}/app/login`);
    await colleague.locator('[data-target="login-dev-user"]').fill('sales@example.com');
    await colleague.locator('[data-target="login-submit"]').click();
    await expect(colleague.locator('[data-target="active-user"]')).toBeVisible();
    await openModule(colleague, 'nav-todo', /\/app\/todo$/);
    await expect(task(colleague)).toBeVisible();
    await expect(colleague.getByText(subtaskTitle, { exact: true })).toBeVisible();

    await task(page).getByRole('button', { name: 'Edit', exact: true }).click();
    await assignee().selectOption('');
    await task(page).getByRole('button', { name: 'Save', exact: true }).click();
    await expect(task(page)).toHaveCount(0);
    await colleague.locator('[data-target="todo-refresh"]').click();
    await expect(task(colleague)).toHaveCount(0);
  } finally {
    await colleague.close();
  }

  await page.getByRole('combobox', { name: 'Task list' }).selectOption('mine');
  await expect(task(page)).toBeVisible();
  await task(page).locator('[data-target^="todo-link-"]').click();
  await expect(page).toHaveURL(new RegExp(`/app/helpdesk/${ticket.ticket_id}$`));
  await expect(page.locator('[data-target="ticket-checklist"]').locator(progress)).toHaveText('Checklist: 1/1');
});
