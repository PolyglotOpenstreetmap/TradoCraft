# 0106 — MRP reschedule proposals for open orders

**Status:** Accepted (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) only generates proposals to create
*new* purchase or production orders. When demand shifts earlier or later—or is cancelled—existing
open purchase orders and released production orders are left on their original dates, causing
either unnecessary new proposals (when an open order arrives after a moved-up demand) or excess
early inventory.

**Decision.** Extend `tradocraft-mrp` to emit reschedule proposals alongside buy/build proposals.

1. **Proposal kinds.** Extend `mrp.proposals` (`kind` enum) with `reschedule_in` (pull an open
   order earlier) and `reschedule_out` (push an open order later), referencing the target
   `purchase_order_id` or `production_order_id` and recording `current_date` alongside the
   suggested `need_date`.
2. **Detection in `engine`.** During the day-by-day projection:
   - When a shortfall occurs before an existing open receipt (PO or MO) within the horizon, and
     moving that receipt earlier covers the shortfall without violating `today`, emit a
     `reschedule_in` proposal instead of a duplicate buy/build proposal.
   - When an open receipt arrives significantly earlier than the first uncovered demand (beyond a
     configurable tolerance, default 3 days) or has no remaining demand within the horizon, emit a
     `reschedule_out` proposal. For purchase orders with multiple open lines sharing the order's
     `expected_delivery_date`, only propose moving the whole order when the new date is valid for
     every open line on that PO; otherwise require a line-level reschedule.
3. **Actions.**
   - `POST /mrp/proposals/{id}/convert` (or `apply`) acquires the MRP company advisory lock and
     checks at write time that the target PO or production order still has the recorded `status` and
     `current_date`; if either differs, it refuses with `409 Conflict` and does not write. Direct
     PO/MO edits outside MRP do not take the MRP advisory lock, so this write-time check protects
     against concurrent order changes before updating `expected_delivery_date` or the production
     order's target ready date (and recording an audit event).
   - `POST /mrp/proposals/{id}/dismiss` sets the reschedule proposal aside, consistent with
     buy/build proposals.
   - Gated by `purchasing.write` for PO reschedules and `production.write` for MO reschedules.

**Consequences.**

- Planners see actionable "pull in" / "push out" suggestions on `/mrp` instead of duplicate orders.
- Rescheduling a PO does not automatically notify the supplier; communicating the date change
  remains a manual step.
