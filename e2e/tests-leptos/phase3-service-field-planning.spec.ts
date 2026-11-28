import { expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

async function pickFirstSearchOption(page: Page, target: string, searchText: string): Promise<void> {
  const input = page.locator(`[data-target="${target}-input"]`);
  await input.click();
  await input.fill(searchText);
  const firstOpt = page.locator(`[data-target="${target}-option-0"]`);
  await expect(firstOpt).toBeVisible();
  await firstOpt.click();
}

test.describe('Phase 3 — After-Sales Service, Field Operations & Planning', () => {
  test('repairs departments, incoming packages, intake, and repair detail lifecycle', async ({
    page,
    request,
  }) => {
    const errors = attachErrorCollector(page);
    const suffix = Date.now().toString(36).toUpperCase();

    const custRes = await request.get(`${api}/customers?limit=1`, { headers: asAdmin });
    expect(custRes.ok(), await custRes.text()).toBeTruthy();
    const {
      items: [customer],
    } = (await custRes.json()) as { items: Array<{ id: string; code: string; name: string }> };

    await signInAsAdmin(page);

    // 1. Repairs hub -> Departments -> create department -> back to Repairs
    await openModule(page, 'nav-repairs', /\/app\/repairs$/);
    await expect(page.locator('[data-target="repairs-page"]')).toBeVisible();

    await page.locator('[data-target="repairs-departments-link"]').click();
    await expect(page).toHaveURL(/\/app\/repairs\/departments$/);
    await expect(page.locator('[data-target="repair-departments-page"]')).toBeVisible();

    const deptCode = `D${suffix.slice(-5)}`;
    const deptName = `E2E Bench ${suffix}`;
    await page.locator('[data-target="dept-new-btn"]').click();
    await page.locator('[data-target="dept-code"]').fill(deptCode);
    await page.locator('[data-target="dept-name"]').fill(deptName);
    await page.locator('[data-target="dept-submit"]').click();
    await expect(page.locator(`[data-target="dept-row-${deptCode}"]`)).toBeVisible();

    await page.locator('[data-target="departments-back"]').click();
    await expect(page).toHaveURL(/\/app\/repairs$/);

    // 2. Packages -> register package -> open parcel as repair
    await openModule(page, 'nav-packages', /\/app\/packages$/);
    await expect(page.locator('[data-target="packages-page"]')).toBeVisible();

    const tracking = `TRK-${suffix}`;
    await page.locator('[data-target="packages-new-btn"]').click();
    await page.locator('[data-target="pkg-form-sender"]').fill(`Sender ${suffix}`);
    await page.locator('[data-target="pkg-form-carrier"]').fill('DHL');
    await page.locator('[data-target="pkg-form-tracking"]').fill(tracking);
    await page.locator('[data-target="pkg-form-submit"]').click();

    await expect(page.locator('[data-target="pkg-detail-status"]')).toContainText('Registered');
    await page.locator('[data-target="pkg-open-kind"]').selectOption('repair');
    await pickFirstSearchOption(page, 'pkg-open-customer', customer.name);
    await page.locator('[data-target="pkg-open-submit"]').click();
    await expect(page.locator('[data-target="pkg-detail-status"]')).toContainText('Open');
    await page.keyboard.press('Escape');

    // 3. Intake -> select package -> create & link new repair -> open repair detail
    await openModule(page, 'nav-intake', /\/app\/intake$/);
    await expect(page.locator('[data-target="intake-page"]')).toBeVisible();

    const queueBtn = page
      .locator('[data-target="intake-queue"] button')
      .filter({ hasText: customer.name })
      .first();
    await expect(queueBtn).toBeVisible();
    await queueBtn.click();

    await page.locator('[data-target="intake-new-repair-btn"]').click();
    await page.locator('[data-target="intake-new-product-desc"]').fill(`Control Board ${suffix}`);
    await page.locator('[data-target="intake-new-serial"]').fill(`SN-${suffix}`);
    await page.locator('[data-target="intake-new-fault"]').fill('No power on startup');
    await page.locator('[data-target="intake-new-submit"]').click();

    await expect(page.locator('[data-target="intake-linked-repairs"]')).toContainText(`Control Board ${suffix}`);
    await page
      .locator('[data-target="intake-linked-repairs"] a')
      .first()
      .click();

    // 4. Repair Detail -> save findings, route, advance status, recheck warranty
    await expect(page).toHaveURL(/\/app\/repairs\/[0-9a-f-]+$/);
    await expect(page.locator('[data-target="repair-detail-page"]')).toBeVisible();

    await page.locator('[data-target="repair-findings-input"]').fill('Blown input fuse replaced');
    await page.locator('[data-target="repair-diagnosis-input"]').fill('Power surge');
    await page.locator('[data-target="repair-findings-save"]').click();

    await page.locator('[data-target="repair-note-input"]').fill(`E2E bench note ${suffix}`);
    await page.locator('[data-target="repair-note-submit"]').click();
    await expect(page.locator('[data-target="repair-events-list"]')).toContainText(`E2E bench note ${suffix}`);

    await page.locator('[data-target="repair-warranty-recheck"]').click();
    await expect(page.locator('[data-target="repair-warranty-card"]')).toBeVisible();

    errors.assertClean();
  });

  test('field service contracts, job execution, signature decline, completion, and customer equipment', async ({
    page,
    request,
  }) => {
    const errors = attachErrorCollector(page);
    const suffix = Date.now().toString(36).toUpperCase();

    const custRes = await request.get(`${api}/customers?limit=1`, { headers: asAdmin });
    expect(custRes.ok(), await custRes.text()).toBeTruthy();
    const {
      items: [customer],
    } = (await custRes.json()) as { items: Array<{ id: string; code: string; name: string }> };

    await signInAsAdmin(page);

    // 1. Field Service -> Maintenance Contracts -> Create & Activate
    await openModule(page, 'nav-jobs', /\/app\/jobs$/);
    await expect(page.locator('[data-target="field-jobs-page"]')).toBeVisible();

    await page.locator('[data-target="field-contracts-link"]').click();
    await expect(page).toHaveURL(/\/app\/jobs\/contracts$/);
    await expect(page.locator('[data-target="field-contracts-page"]')).toBeVisible();

    const contractTitle = unique('Annual HVAC Contract');
    await page.locator('[data-target="contract-new-btn"]').click();
    await pickFirstSearchOption(page, 'contract-new-customer', customer.name);
    await page.locator('[data-target="contract-new-title"]').fill(contractTitle);
    await page.locator('[data-target="contract-new-start"]').fill('2026-12-01');
    await page.locator('[data-target="contract-new-visit-title"]').fill('Annual Filter Check');
    await page.locator('[data-target="contract-new-submit"]').click();

    await expect(page).toHaveURL(/\/app\/jobs\/contracts\/[0-9a-f-]+$/);
    await expect(page.locator('[data-target="field-contract-detail-page"]')).toBeVisible();
    await page.locator('[data-target="contract-activate"]').click();
    await expect(page.locator('[data-target="field-contract-status"]')).toContainText('active');

    // 2. Navigate to Field Jobs -> Create job -> Detail lifecycle
    await openModule(page, 'nav-jobs', /\/app\/jobs$/);
    const jobTitle = unique('Heat Pump Inspection');
    await page.locator('[data-target="field-new-job-btn"]').click();
    await pickFirstSearchOption(page, 'new-job-customer', customer.name);
    await page.locator('[data-target="new-job-title"]').fill(jobTitle);
    await page.locator('[data-target="new-job-instructions"]').fill('Check refrigerant pressure');
    await page.locator('[data-target="new-job-tasks"]').fill('Inspect coils\nVerify thermostat');
    await page.locator('[data-target="new-job-submit"]').click();

    await expect(page).toHaveURL(/\/app\/jobs\/[0-9a-f-]+$/);
    await expect(page.locator('[data-target="field-job-detail-page"]')).toBeVisible();
    await expect(page.locator('[data-target="field-job-status"]')).toContainText('Planned');

    // Start job
    await page.locator('[data-target="field-job-start"]').click();
    await expect(page.locator('[data-target="field-job-status"]')).toContainText('In progress');

    // Add & toggle checklist task
    await page.locator('[data-target="field-task-input"]').fill('Tighten terminals');
    await page.locator('[data-target="field-task-submit"]').click();
    await expect(page.locator('[data-target="field-job-tasks"]')).toContainText('Tighten terminals');

    // Add work log (must be in the past; backend rejects future work logs)
    await page.locator('[data-target="field-worklog-kind"]').selectOption('work');
    await page.locator('[data-target="field-worklog-start"]').fill('2026-11-20T09:00');
    await page.locator('[data-target="field-worklog-end"]').fill('2026-11-20T10:30');
    await page.locator('[data-target="field-worklog-notes"]').fill(`Diagnostic ${suffix}`);
    await page.locator('[data-target="field-worklog-submit"]').click();
    await expect(page.locator('[data-target="field-job-work-logs"]')).toContainText(`Diagnostic ${suffix}`);

    // Add part
    await page.locator('[data-target="field-part-desc"]').fill(`Sensor ${suffix}`);
    await page.locator('[data-target="field-part-submit"]').click();
    await expect(page.locator('[data-target="field-job-parts"]')).toContainText(`Sensor ${suffix}`);

    // Decline signature & complete job
    await page.locator('[data-target="field-sig-decline-btn"]').click();
    await page.locator('[data-target="field-sig-decline-signer"]').fill('Site Manager');
    await page.locator('[data-target="field-sig-decline-reason"]').fill('Approved by phone');
    await page.locator('[data-target="field-sig-decline-submit"]').click();
    await expect(page.locator('[data-target="field-sig-declined-info"]')).toContainText('Approved by phone');

    await page.locator('[data-target="field-job-complete"]').click();
    await page.locator('[data-target="field-complete-notes"]').fill('All checks complete');
    await page.locator('[data-target="field-complete-submit"]').click();
    await expect(page.locator('[data-target="field-job-status"]')).toContainText('Completed');

    // 3. Customer equipment link
    await page.locator('[data-target="field-job-equipment-link"]').click();
    await expect(page).toHaveURL(new RegExp(`/app/jobs/equipment/${customer.id}$`));
    await expect(page.locator('[data-target="customer-equipment-page"]')).toBeVisible();

    errors.assertClean();
  });

  test('planning board, agenda, settings, skills, absences, and backlog scheduling', async ({
    page,
    request,
  }) => {
    const errors = attachErrorCollector(page);
    const suffix = Date.now().toString(36).toUpperCase();

    const custRes = await request.get(`${api}/customers?limit=1`, { headers: asAdmin });
    expect(custRes.ok(), await custRes.text()).toBeTruthy();
    const {
      items: [customer],
    } = (await custRes.json()) as { items: Array<{ id: string }> };

    const today = new Date().toISOString().slice(0, 10);
    const boardRes = await request.get(`${api}/planning/board?from=${today}&to=${today}`, {
      headers: asAdmin,
    });
    expect(boardRes.ok(), await boardRes.text()).toBeTruthy();
    const board = (await boardRes.json()) as {
      technicians: Array<{ user_id: string; display_name: string }>;
    };

    let tempTechId: string | null = null;
    if (board.technicians.length === 0) {
      const createTech = await request.post(`${api}/admin/users`, {
        headers: asAdmin,
        data: {
          email: `e2e-tech-${suffix.toLowerCase()}@example.test`,
          display_name: `Tech ${suffix}`,
          roles: ['technician'],
          disabled_modules: [],
        },
      });
      expect(createTech.ok(), await createTech.text()).toBeTruthy();
      const created = (await createTech.json()) as { user_id: string };
      tempTechId = created.user_id;
    }

    // Create an unscheduled planned job so it sits in the Planning backlog
    const jobRes = await request.post(`${api}/field/jobs`, {
      headers: asAdmin,
      data: {
        customer_id: customer.id,
        title: `Plan Job ${suffix}`,
        kind: 'maintenance',
        priority: 'high',
      },
    });
    expect(jobRes.ok(), await jobRes.text()).toBeTruthy();
    const { job: createdJob } = (await jobRes.json()) as { job: { id: string; number: string } };

    await signInAsAdmin(page);
    await openModule(page, 'nav-planning', /\/app\/planning$/);
    await expect(page.locator('[data-target="planning-page"]')).toBeVisible();
    await expect(page.locator('[data-target="planning-board-grid"]')).toBeVisible();
    await expect(page.locator('[data-target="planning-backlog"]')).toContainText(createdJob.number);

    // Toggle Agenda and back to Board
    await page.locator('[data-target="planning-view-agenda"]').click();
    await expect(page.locator('[data-target="planning-agenda-view"]')).toBeVisible();
    await page.locator('[data-target="planning-view-board"]').click();
    await expect(page.locator('[data-target="planning-board-grid"]')).toBeVisible();

    // Open Planning Settings
    await page.locator('[data-target="planning-settings-link"]').click();
    await expect(page).toHaveURL(/\/app\/planning\/settings$/);
    await expect(page.locator('[data-target="planning-settings-page"]')).toBeVisible();
    await page.locator('[data-target="planning-setting-save"]').click();

    // Create & delete a Skill
    await page.locator('[data-target="planning-settings-tabs-skills"]').click();
    await expect(page.locator('[data-target="planning-settings-skills"]')).toBeVisible();
    const skillCode = `SK${suffix.slice(-5)}`;
    await page.locator('[data-target="planning-skill-code"]').fill(skillCode);
    await page.locator('[data-target="planning-skill-name"]').fill(`Skill ${suffix}`);
    await page.locator('[data-target="planning-skill-submit"]').click();
    const skillRow = page
      .locator('[data-target="planning-settings-skills"] table tbody tr')
      .filter({ hasText: skillCode });
    await expect(skillRow).toBeVisible();
    await skillRow.getByRole('button', { name: 'Delete' }).click();
    await expect(skillRow).toHaveCount(0);

    // Record & delete an Absence
    await page.locator('[data-target="planning-settings-tabs-absences"]').click();
    await expect(page.locator('[data-target="planning-settings-absences"]')).toBeVisible();
    await page.locator('[data-target="planning-absence-note"]').fill(`Holiday ${suffix}`);
    await page.locator('[data-target="planning-absence-submit"]').click();
    const absRow = page
      .locator('[data-target="planning-settings-absences"] table tbody tr')
      .filter({ hasText: `Holiday ${suffix}` });
    await expect(absRow).toBeVisible();
    await absRow.getByRole('button', { name: 'Delete' }).click();
    await expect(absRow).toHaveCount(0);

    // Return to Planning Board and schedule the job from Backlog
    await page.locator('[data-target="planning-back-link"]').click();
    await expect(page).toHaveURL(/\/app\/planning$/);

    const backlogRow = page
      .locator('[data-target="planning-backlog"] table tbody tr')
      .filter({ hasText: createdJob.number });
    await expect(backlogRow).toBeVisible();
    await backlogRow.getByRole('button', { name: 'Schedule' }).click();
    await expect(page.locator('[data-target="planning-schedule-modal"]')).toBeVisible();

    // Pick first technician and a weekday morning within the displayed 7-day range
    const monday = new Date();
    const offsetToMon = (8 - monday.getUTCDay()) % 7;
    monday.setUTCDate(monday.getUTCDate() + offsetToMon);
    const workDay = monday.toISOString().slice(0, 10);
    await page.locator('[data-target="planning-modal-start"]').fill(`${workDay}T09:00`);
    await page.locator('[data-target="planning-modal-end"]').fill(`${workDay}T11:00`);

    const firstTechCb = page.locator('[data-target="planning-schedule-modal"] input[type="checkbox"]').first();
    await firstTechCb.check();
    await page.locator('[data-target="planning-modal-check"]').click();
    await page.locator('[data-target="planning-modal-save"]').click();

    await expect(page.locator('[data-target="planning-schedule-modal"]')).toHaveCount(0);
    await expect(page.locator('[data-target="planning-backlog"]')).not.toContainText(createdJob.number);
    await expect(page.locator('[data-target="planning-board-grid"]')).toContainText(createdJob.number);

    if (tempTechId) {
      await request.put(`${api}/admin/users/${tempTechId}`, {
        headers: asAdmin,
        data: {
          display_name: `Tech ${suffix}`,
          roles: ['technician'],
          disabled_modules: [],
          active: false,
        },
      });
    }

    errors.assertClean();
  });
});
