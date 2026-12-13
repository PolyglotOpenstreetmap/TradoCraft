# Qodo review: migrations/

- Date: 2026-12-09
- Commit reviewed: `143f5ad12deb0f51aa6af1febc02879bb5e5b6e4` (branch `feat/supplier-calendar-screen`)
- Scope: `migrations`
- Mode: `--full --deep`
- Reviewed as a partial tree (only the scope was submitted), so findings about missing files or build failures may be artifacts: marked `needs-check`.

## Findings

### Ticket mail keeps the wrong company

- Level: remediation_recommended · Correctness
- Location: `migrations/20270127000004_helpdesk_articles_company_id.sql:18-19`
- Status: fixed (c250d4b)
- Resolution: `20270316000001` re-derives the article's company from its ticket on every insert and on updates of `ticket_id` or `company_id`, repairs mismatched rows, and adds a composite `(ticket_id, company_id)` key to `helpdesk.tickets` so a ticket cannot change company while it has articles; `20270316000002` validates it.

`articles_set_company` copies the ticket’s company only on insert and never checks the stored company again. Reassigning an article to a ticket in a different company, changing the owning ticket’s company, or updating the article’s company directly leaves message-ID uniqueness scoped to the wrong company.

### Stock units can change on first move

- Level: remediation_recommended · Correctness
- Location: `migrations/20261201000001_inventory.sql:194-195`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000001_inventory_integrity.sql` locks the product row for update in the guard, which waits for moves in flight, before it looks for moves.

`guard_product_stock_setup` checks for stock moves without serializing against inserts into `inventory.stock_moves`. A non-key update of a product’s unit or tracking can pass while another transaction posts its first move, committing a ledger entry alongside a stock setup the guard was supposed to preclude.

### Fully consumed stock cannot reach zero

- Level: remediation_recommended · Correctness
- Location: `migrations/20261201000001_inventory.sql:220-222`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000001_inventory_integrity.sql` lets a closed reservation hold quantity 0 (active rows must still hold something; added NOT VALID, validated by `20270315000005`); the application keeps the last quantity, so no code changed.

`inventory.reservations.quantity` must be strictly positive even when the reservation is marked `consumed`. A full consumption using the documented rule of subtracting from the remaining quantity and closing the row at zero fails the check.

### Stock reversals can alter other stock

- Level: remediation_recommended · Correctness
- Location: `migrations/20261201000001_inventory.sql:140-140`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000001_inventory_integrity.sql` adds a trigger that checks company, product, quantity, swapped locations, lot and serial unit of a reversal against its original.

`inventory.stock_moves.reversed_of` verifies that the original exists but not that the new move reverses it. A reversal using the wrong product, quantity, or direction is permanently accepted and occupies the original move’s only reversal slot.

### Price lists can lose all languages

- Level: remediation_recommended · Correctness
- Location: `migrations/20270217000001_price_lists.sql:68-69`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000002_price_list_integrity.sql` locks the zone row in the commit-time check, so concurrent deletes serialise.

`check_price_list_zone_has_language` checks for remaining languages at commit without serializing changes for the same zone. If two transactions each delete a different language from a two-language zone and both checks run before either commits, each sees the other language and both can commit.

### Price groups can disappear from roots

- Level: remediation_recommended · Correctness
- Location: `migrations/20270217000001_price_lists.sql:101-102`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000002_price_list_integrity.sql` adds a trigger that refuses a parent that is a descendant of the group (price list row locked).

`price_list_groups` rejects direct self-parenting but accepts longer cycles between groups in the same list. If two groups become each other’s parent, neither can be reached from a root, so traversing the price list from its chapters skips both groups and their contents.

### A company can lose its default language

- Level: remediation_recommended · Correctness
- Location: `migrations/20270307000001_company_languages.sql:34-36`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000003_company_default_language.sql` adds deferred constraint triggers on companies and company_languages.

`companies_default_language_row` seeds the language membership only when the company is inserted. Changing the default to an unconfigured language or deleting the current default’s membership row leaves the company with a default outside its configured language set.

### Ticket bundles can nest or loop

- Level: remediation_recommended · Correctness
- Location: `migrations/20270221000001_helpdesk_ticket_links.sql:22-25`
- Status: fixed (c250d4b)
- Resolution: `20270316000001` adds the trigger `ticket_links_check_shape`: for `bundle` and `duplicate` links neither end may already be on the other side of a link of the same kind, under a per-company advisory lock. Chains that already exist are not rewritten.

`ticket_links_one_parent_idx` only limits incoming bundle links; it does not prevent a bundle child from also being a parent. The same gap in `ticket_links_one_original_idx` lets a duplicate serve as an original, so distinct pairs can form chains or cycles in both relationship types.

### Companies can use another’s price zone

- Level: remediation_recommended · Correctness
- Location: `migrations/20261105000003_products_pricing.sql:33-34`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000004_company_scoped_zone_and_supplier.sql` adds composite (company_id, zone) keys (NOT VALID, validated by `20270315000005` unless old rows are bad).

`zone_prices`, `customer_terms`, and `price_list_zones` reference a price zone by ID without matching its company. A company can store commercial terms or a printable list against another company’s zone, or occupy that zone’s unique price slot for a product and date.

### Stock moves can cross company ledgers

- Level: remediation_recommended · Correctness
- Location: `migrations/20261201000001_inventory.sql:125-127`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000001_inventory_integrity.sql` adds composite (company_id, id) keys from locations, moves, balances, serial stock and reservations (NOT VALID, validated by `20270315000005` unless old rows are bad).

`inventory.stock_moves` matches its endpoints and lot by ID alone, and locations likewise match their warehouse by ID alone. A move can be attributed to one company while using another company’s locations or lot, and the balance table accepts the same inconsistent location and company combination.

### Orders can use another firm’s supplier

- Level: remediation_recommended · Correctness
- Location: `migrations/20270109000001_purchasing.sql:54-54`
- Status: fixed (b1dd6cf)
- Resolution: `20270315000004_company_scoped_zone_and_supplier.sql` adds composite (company_id, supplier) keys on orders, supplier products and closures.

`purchase_orders`, `supplier_products`, and the supplier closure table check supplier existence but not supplier ownership. A company can record an order, product terms, or a closure against a supplier belonging to a different company while all foreign keys still pass.

### Tickets can route to another firm

- Level: remediation_recommended · Correctness
- Location: `migrations/20261109000001_helpdesk_sla_teams.sql:32-32`
- Status: fixed (c250d4b)
- Resolution: `20270316000001` replaces the team keys of `helpdesk.settings`, `tickets` and `mailboxes` with composite `(team_id, company_id)` keys (mailboxes keep `ON DELETE SET NULL (team_id)`); foreign teams on existing rows are cleared first; `20270316000002` validates them.

`helpdesk.settings.default_team_id`, `tickets.team_id`, and `mailboxes.team_id` validate team IDs without matching the company. An incoming ticket can therefore be assigned to a different company’s team through either the company default or the mailbox’s routing setting.

### Companies can link each other’s tickets

- Level: remediation_recommended · Correctness
- Location: `migrations/20270221000001_helpdesk_ticket_links.sql:11-14`
- Status: fixed (c250d4b)
- Resolution: `20270316000001` replaces both ticket keys of `helpdesk.ticket_links` with composite `(ticket_id, company_id)` keys; links across companies are deleted first; `20270316000002` validates them.

`helpdesk.ticket_links` validates `source_id` and `target_id` independently of its `company_id`. A bundle, duplicate, or related-ticket link can therefore connect tickets belonging to different companies or be filed under a third company.

### Import jobs can take another firm’s file

- Level: remediation_recommended · Correctness
- Location: `migrations/20270208000001_imports.sql:38-41`
- Status: fixed (c250d4b)
- Resolution: `20270316000003` replaces the file key of `core.import_jobs` with a composite `(file_id, company_id)` key (`ON DELETE SET NULL (file_id)`); a foreign file reference is cleared first.

`core.import_jobs.file_id` validates only that the file exists, independently of `company_id`. A queued job can thus point to a different company’s uploaded input even though its results and history belong to the job’s company.

### Files can attach to unrelated notes

- Level: remediation_recommended · Correctness
- Location: `migrations/20270224000002_chatter_files.sql:10-10`
- Status: fixed (c250d4b)
- Resolution: `20270316000003` adds a composite key from `chatter.message_files` to `chatter.messages` on `(id, company_id, record_kind, record_id)`; a file linked to a note of another record is detached first (the clean-up job removes unposted files).

`chatter.message_files.message_id` does not check that the note has the same company, record kind, and record ID as the upload. When the note is posted, a file staged for one record can become linked to a note under another record, and deleting that note cascades to the mismatched attachment.

### Staff opt-outs can lose their author

- Level: remediation_recommended · Observability
- Location: `migrations/20270306000001_mailing_opt_outs.sql:11-13`
- Status: fixed (c250d4b)
- Resolution: `20270316000004` adds `CHECK (source <> 'staff' OR recorded_by IS NOT NULL)` as NOT VALID: new and changed rows are checked, old rows without an author cannot be repaired. The API already always sets the actor.

`crm.mailing_opt_outs` permits `source = 'staff'` without `recorded_by`. Any staff-sourced write that omits the actor leaves a permanent opt-out record that cannot identify the person who recorded it.

### File storage cutover wipes non-file records

- Level: remediation_recommended · Reliability
- Location: `migrations/20270220000001_filesystem_file_storage.sql:9-15` (truncations), `migrations/20270220000001_filesystem_file_storage.sql:20-27` (outbox attachment payload and metadata)
- Status: dismissed (migration is immutable; unsafe upgrades are already refused)
- Resolution: The v0.2.0 cutover is documented as pre-alpha ("existing DB-stored blobs are dropped without backfill") and cannot be edited, as it has run and its checksum is fixed. `run_migrations` in `apps/api/src/lib.rs` already refuses to run it on a database with file rows, field signatures, import files or jobs, or queued attachments and raw mail, and `apps/api/tests/file_storage_migration.rs` covers it. A new migration cannot restore what the cutover dropped, so nothing more is changed here.

`TRUNCATE TABLE core.files CASCADE` and `TRUNCATE TABLE core.import_files CASCADE` empty entire referencing tables without checking whether a row points to a file or honoring `ON DELETE SET NULL`. On a populated upgrade, field jobs lose their fileless refusal records, including reasons and capture times. Completed import history and results are erased along with queued and running import jobs.

The outbox changes separately drop `attachment_data` and clear `attachment_name` and `attachment_type`. Queued mail remains in the outbox and can be sent without its original attachments.

The cutover shipped in v0.2.0, the first tagged release. The API now checks for affected legacy
data before running migrations, including in `tradocraft-api migrate` mode. The check stops an
unsafe upgrade. A populated pre-release database still needs a separate data-preserving cutover.

### To-do trees can span two companies

- Level: remediation_recommended · Correctness
- Location: `migrations/20270202000001_todo.sql:59-65`
- Status: fixed (c250d4b)
- Resolution: `20270316000005` replaces `todo.check_parent()`: a root with sub-items in its company cannot be moved to another company.

`todo.check_parent()` compares `NEW.company_id` with the parent’s company only inside `IF NEW.parent_id IS NOT NULL` and never checks the item’s children. A company update on a root with sub-items fires the trigger but skips that branch, leaving the sub-items in their original company even though deleting the root still cascades to them.

