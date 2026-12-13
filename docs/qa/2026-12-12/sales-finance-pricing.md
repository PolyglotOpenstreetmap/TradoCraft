# Qodo review: crates/sales + crates/finance + crates/pricing

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/sales`, `crates/finance`, `crates/pricing`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Order PDFs can go to the wrong contact

- Level: action_required · Correctness
- Location: `crates/sales/src/orders.rs:1175-1175`
- Status: open

`recipient` picks a ticket matching either the order or its quotation and sorts by `(t.order_id = $2) DESC`. For a ticket linked only to the quotation, `order_id` is NULL, and PostgreSQL sorts NULL first under `DESC`, so the quotation ticket wins over a ticket linked directly to the order. Sending (`orders.rs:1362-1367`) then mails that contact and writes it to `sales.orders.contact_id`, which also decides portal visibility for the `own` scope. Sorting with `NULLS LAST` or `COALESCE(t.order_id = $2, false) DESC` fixes it.

### Former recipients can act on orders

- Level: action_required · Security
- Location: `crates/sales/src/order_portal.rs:162-163`
- Status: open (priority requests only; confirmation is guarded)

Both portal mutations check visibility with `load` before the order row is locked. For confirmation the race is closed: `confirm_order` locks and refuses any revision other than the current one (`orders.rs:1490-1502`), and `order_portal::confirm` reloads through `get`, which re-applies the visibility filter after the lock and returns 404, rolling back the transaction (`order_portal.rs:152`, `crates/portal/src/lib.rs:676-685`). `request_priority` has no such recheck: `order_priority::create_request` locks the order (`order_priority.rs:101-105`) but does not check the contact again, so a contact who loses access because staff sent a new revision to someone else at the same moment can still file a priority request. The window is short and the result is a request staff review, but it is a real check-then-act gap.

### Order PDFs show negative discounts

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/order_doc.rs:143-144`
- Status: open

The order confirmation prints the list price and a combined discount `100 - factor` for every discountable line. With a negative rebate (a surcharge) the factor is above 100, so the PDF shows a negative discount next to the lower list price. The quotation PDF treats this case separately and prints only the resulting net price (`crates/sales/src/pdf.rs:134-151`), so the same line looks different on the quotation and on the order.

### Huge quantities crash the request thread

- Level: remediation_recommended · Reliability
- Location: `crates/pricing/src/lib.rs:116-116`
- Status: open

`price_line` multiplies the net unit price by the quantity with plain `Decimal` `*`, which panics on overflow, and only checks that the quantity is positive. Callers do not bound the quantity or a price entered for a price-on-request product (`crates/sales/src/service.rs:343-391`, `crates/sales/src/orders.rs:921-928`), so a large enough JSON value panics before the `numeric(18,4)` column could refuse it. There is no `panic = "abort"` profile, so the server keeps running, but the request ends in a dropped connection instead of a 422. `totals` (`lib.rs:138-159`) has the same unchecked sums.

### Quotes reuse freight after edits

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:142-145`
- Status: open (delivery country changes only)

`shipping::sync` keeps a `quoted` request and its amount as long as some line still needs a carrier quote. For changed quantities this is a documented, deliberate simplification (`docs/adr/0026-shipping-workflow-and-purpose.md:36-38`). A change of `delivery_country_code` is not covered by that decision: the old freight price stays on the quotation and passes the send check, although it was quoted for a different destination.

### Large supplier invoice lines can panic

- Level: informational · Reliability
- Location: `crates/finance/src/invoices.rs:390-391`
- Status: open

`validate_lines` checks `quantity * unit_price` and `net * vat_rate` with `checked_mul`, but caps neither the quantity nor the price, only their scale (`invoices.rs:322`). `insert_lines` then adds `l.net + l.vat` and the running net and VAT totals with plain `+`, which panics if the sum leaves the `Decimal` range. The input needed is absurd, but it bypasses the existing "amount too large" error and ends the request with a panic.

### Fine price increments round incorrectly

- Level: informational · Correctness
- Location: `crates/pricing/src/lib.rs:326-326`
- Status: open

`change_price` rounds to the chosen step and then rounds the result again to 4 decimals. The bulk price change accepts any step above 0 and up to 100 with no limit on decimals (`crates/products/src/bulk.rs:101-106`), so a step like `0.00003` gives results that are not multiples of it (`0.00006` becomes `0.0001`). Refusing steps with more than 4 decimals would match the stored precision.

### Sent imports lack a send date

- Level: informational · Correctness
- Location: `crates/sales/src/quotation_import.rs:418-421`
- Status: open

An imported quotation with status `sent` gets its status set but `sent_at` stays NULL; the normal send sets it (`crates/sales/src/routes.rs:743`). The import file has no send date (`quotation_import.rs:50-59`), so `now()` would not be accurate either, but reports that filter or show `sent_at` (`crates/reports/src/catalog.rs:128`) treat these quotations as never sent. Using the quote date, or documenting the gap, would settle it.

### Staff can copy other customers' data

- Level: action_required · Security
- Location: `crates/finance/src/billing.rs:1309-1309`
- Status: dismissed (customers are shared master data by design)

Customers have no `company_id` on purpose: `crm.customers` is master data shared by all companies of the installation, with per-company terms in separate tables (`docs/adr/0003-multi-company.md:12-14`, `migrations/20261105000002_crm.sql:1-2`). Looking a customer up globally in `register_legacy_invoice`, the open-order import and the rebate handlers is therefore the intended model, and every record created there carries the acting company's `company_id`. The reviewer did not have the ADR or the migration in the partial tree.

### Approved rebates show revised sales

- Level: remediation_recommended · Correctness
- Location: `crates/finance/src/customer_rebates.rs:548-551`
- Status: dismissed (documented behaviour)

An approved rate is stored with the eligible sales it was based on so it survives later changes to the inputs, and the review then returns the stored `approved_rate` next to the current calculation, with no re-approval. This is written down as the decision in `docs/adr/0097-customer-billing-and-rebates.md:104-115`, and `approve_rate` stores the figures at `customer_rebates.rs:736-747`. Editing an opening balance afterwards changes the shown proposal, not the approved rate, as intended.

### Freight quotes bypass carrier outreach

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:512-515`
- Status: dismissed (the send check needs a price entered by logistics, not a recorded outreach)

The workflow requirement is that a person sets the freight price before the customer sees the quotation (`docs/adr/0026-shipping-workflow-and-purpose.md:5-6`). Entering a quote needs `shipping.manage` (`shipping.rs:506`), records `quoted_by` and `quoted_at`, and is audited (`shipping.rs:549`). The `requested` step is a progress marker for logistics; skipping it when the price is already known does not let an unpriced quotation through.

### Freight retries overwrite outreach

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:461-461`
- Status: open

Accepting `requested` as well as `open` is explicit at `shipping.rs:461`, so logistics can record that they asked another carrier. But the call overwrites the row's `carrier`, `notes`, `requested_at` and `requested_by` (`shipping.rs:467-475`), and its audit entry records only the carrier (`shipping.rs:477-485`). The notes of an earlier request, such as the price or delivery terms a carrier gave, are therefore lost when logistics asks the next carrier, and the audit log cannot bring them back. Recording the notes in the audit entry, or keeping one row per outreach, would preserve them.

### Order product sets repeat products

- Level: informational · Correctness
- Location: `crates/sales/src/cooccurrence.rs:14-14`
- Status: dismissed (deduplicated by the consumer)

The query can return the same product more than once per order, but `count_pairs` turns each order's list into a `BTreeSet` before counting (`crates/products/src/relations.rs:439-440`). Repeated lines therefore do not inflate the single or pair counts.
