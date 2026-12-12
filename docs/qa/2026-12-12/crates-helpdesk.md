# Qodo review: crates/helpdesk

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/helpdesk`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Former staff still get ticket emails

- Level: action_required · Security
- Location: `crates/helpdesk/src/collab.rs:421-424`
- Status: open

`core.user_companies` has an `active` flag (`migrations/20270106000001_modules_users_admin.sql:7-9`), and deactivating a member keeps the row and leaves the user's watcher rows in place. `notify_watchers` (`collab.rs:420-426`) only checks `core.users.active` and never looks at the membership, so a user who was removed from this company but is still active elsewhere keeps getting ticket numbers and subjects by mail. `recipients_of` (`collab.rs:395-401`), used for escalation and delegation mail, joins the membership without `uc.active`, so it mails deactivated members too. Other helpdesk mail already checks both flags (`automail.rs:236-239`, `automail.rs:262`).

### Outside senders can reopen tickets

- Level: action_required · Security
- Location: `crates/helpdesk/src/ingest.rs:233-236`
- Status: open

Threading on the `[Ticket#...]` subject tag is the documented design (`docs/adr/0013-helpdesk-email-and-languages.md:12-14`), and ticket numbers are sequential, so anyone can reply onto a ticket, reopen it, notify watchers and fire `customer_replied` rules. The real problem is in the update at `ingest.rs:240-256`: when the ticket has no customer or contact yet, `coalesce` fills them in from whoever sent the reply. A sender whose address matches a CRM contact can claim a ticket that was opened by an unknown address. That ticket and its earlier mails then show up in that contact's portal (`portal.rs:97-99`).

### Reassignments expose old messages

- Level: action_required · Security
- Location: `crates/helpdesk/src/tickets.rs:991-992`
- Status: open

The portal shows every `email_in`, `email_out` and `portal_in` article of a ticket to its customer and, in `own` scope, to its contact (`portal.rs:83`, `portal.rs:97-99`). `update_ticket` (`tickets.rs:986-1007`) changes `customer_id` and `contact_id` without any check or warning, so all earlier correspondence and attachments become visible to the new customer or contact. `merge` (`extras.rs:362-385`) only checks that both tickets have the same customer: it moves articles from another contact's ticket, or from an internal ticket, into the target. Those articles are then shown to the target's contact in the portal. These are agent actions, but nothing tells the agent that the change shares the history.

### Customers see unfilled email fields

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/automail.rs:320-321`
- Status: open

Automation mail that uses a prepared answer is rendered with `render::render` (`automail.rs:320-321`). That renderer leaves an empty or unknown `{{placeholder}}` in the text on purpose, so an agent can fill it in (`render.rs:7-11`). The automation check (`render.rs:77-79`) only rejects unknown names, not values that are empty for the current ticket. So a ticket with no owner or no linked order sends `{{agent.name}}` or `{{order.number}}` to the recipient as literal text. The other unattended senders use `render_complete` and refuse in that case (`links.rs:795-796`, `sla_notice.rs:480-483`).

### Double-clicking Create lead makes duplicate opportunities

- Level: remediation_recommended · Reliability
- Location: `crates/helpdesk/src/tickets.rs:1421-1426`
- Status: open

`create_lead` reads the ticket without a row lock (`tickets.rs:1387`, `load_ticket` has no `FOR UPDATE`) and checks `opportunity_number` before creating an opportunity. Two concurrent requests both pass the check and both create an opportunity. The second `UPDATE` (`tickets.rs:1418-1422`) has no `opportunity_id IS NULL` guard and simply overwrites the first, so one opportunity is left in the pipeline unlinked. Other ticket writers call `checklists::lock_ticket` first (for example `tickets.rs:921`).

### Inactive users can own tickets

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/teams.rs:399-401`
- Status: open

`check_company_user` (`teams.rs:129-131`), the owner check in `update_ticket` (`tickets.rs:974-976`) and the `set_owner` automation action (`automation.rs:601-604`) only test that a `core.user_companies` row exists. They ignore `core.users.active` and `user_companies.active`, so a deactivated user or member can still be made owner by hand or by an older rule. The ticket then sits with someone who can no longer sign in, and assignee mail to them is skipped (`automail.rs:256`).

### Late first replies become on time

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/sla.rs:574-575`
- Status: open

`sync` computes `first_response_due_at` as `created_at + window + paused` (`sla.rs:574`), where `paused` counts every finished pause on the ticket (`sla.rs:549-560`), including pauses that started after the first response. A late first reply that sets the ticket to `pending_customer` starts a pause. When the customer answers, the pause ends and its length is added to the first-response deadline. That can move the deadline past `first_response_at`, so the breach disappears from the ticket and from the breach counts (`sla.rs:399-406`).

### Merged tickets show instant replies

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/extras.rs:400-406`
- Status: open

`merge` sets the target's `first_response_at` to the earlier of the two tickets' values, but the target's `created_at` is unchanged. When an older, already answered ticket is merged into a newer one, the target gets a first response from before it was created. Reports then measure that ticket from `created_at` to `first_response_at` (`reports.rs:581-582`), which gives zero or no working time and makes average response times look better than they were.

### Recipients can get duplicate emails

- Level: remediation_recommended · Reliability
- Location: `crates/helpdesk/src/mailer.rs:85-88`
- Status: open

The worker says that a send with an unknown outcome is never repeated (`mailer.rs:304-306`, and the same at `mailer.rs:458`), but only Graph's `SendUnknown` is treated that way. Any SMTP error, including a lost connection or a timeout after the message data was sent, counts as a retryable failure, and the article is sent again up to five times. The window is small, but in that case the customer gets the same reply or system mail twice.

### Reopenings go missing from history

- Level: remediation_recommended · Observability
- Location: `crates/helpdesk/src/tickets.rs:1751-1754`
- Status: open

`set_status` records a `status` collaboration event (`tickets.rs:578-582`), but three paths change the status directly in SQL without one. These are `log_call` (`tickets.rs:1748-1756`), email ingestion (`ingest.rs:241-243`) and portal replies (`portal.rs:278`). When a customer mail, portal message or call reopens a waiting or closed ticket, the new article shows in the timeline but the status change does not.

### Retired replies still get used

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/automail.rs:277-279`
- Status: open

`automail::send` loads the rule's prepared answer with `answers::load` (`answers.rs:195-197`), which does not filter on `active`, and sends it. A rule saved before the answer was retired keeps mailing the retired text, and nothing warns about it. Bundle replies refuse inactive answers (`links.rs:580-581`), and the `apply_checklist` action skips inactive templates (`docs/adr/0093-helpdesk-ticket-checklists.md:45-48`). `render_answer` (`answers.rs:782`) has the same gap, but there an agent reads and edits the text before sending, so it matters less.

### Tickets link to unrelated quotes

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/classify.rs:35-39`
- Status: open

`find_quotation_numbers` rejects a match that has a letter or digit before it, but after it only rejects a digit (`classify.rs:32`, `classify.rs:37-38`). So `Q2026-00012X` matches quotation `Q2026-00012`. Ingestion then links that quotation and, for a new ticket, makes its creator the owner (`ingest.rs:317-318`). The lookup is limited to the sender's customer when that is known (`ingest.rs:138-140`), so this needs an unrelated Q-prefixed reference in the same format. That is unlikely, but the check is inconsistent and easy to fix.

### Tickets get the wrong checklists

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/checklists.rs:377-380`
- Status: dismissed (team and category are labels by design)

The accepted design says a template's team and category "only describe where a template fits: nothing is applied automatically because of them" (`docs/adr/0093-helpdesk-ticket-checklists.md:35-36`). An agent or a rule can apply any active template on purpose, so not comparing team or category in `apply_template_to_ticket` is intended. The close gate only blocks on items someone chose to add.
