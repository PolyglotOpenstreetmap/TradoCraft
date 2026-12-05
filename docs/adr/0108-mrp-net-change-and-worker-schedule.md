# 0108 — MRP net-change runs and scheduled worker job

**Status:** Proposed (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) runs a full-company MRP
calculation synchronously inside a single `POST /mrp/runs` HTTP request. As the product catalogue,
BOM depth, and open order volume grow, full synchronous runs increase request latency and hold the
company planning lock longer than necessary.

**Decision.** Support incremental net-change MRP runs and scheduled execution in `apps/worker`.

1. **Dirty-product tracking.** Add `mrp.dirty_products` (`company_id`, `product_id`, `marked_at`).
   Planning-relevant mutations (sales order confirmation/changes, stock moves, PO/MO changes, BOM
   activation, product planning parameter edits) mark affected products dirty.
2. **Net-change run (`mode = net_change | regenerative`).**
   - `POST /mrp/runs` accepts an optional `mode` (default `regenerative` for explicit manual runs,
     or `net_change` when requested).
   - A `net_change` run computes the closure of dirty products plus all BOM ancestors and
     descendants, loads and replans only that subgraph under the company planning lock, supersedes
     open proposals only for those products, and clears only the `mrp.dirty_products` marks that
     were read by that run (matching the captured `marked_at` / per-row version `<=` the run's
     snapshot, or serializing marks and runs) so any mark committed after the read survives for
     the next `net_change` run.
   - If the dirty set is empty, a `net_change` run is a fast no-op—except that products with open
     orders previously beyond `horizon_end` must be marked dirty as the horizon advances (or
     periodic `regenerative` runs must be scheduled frequently enough) so entering demand is planned.
3. **Scheduled worker job.** Add a per-company MRP schedule configuration (`mrp.schedules`:
   `enabled`, `cron` or interval, `horizon_days`, `mode`) and a polling pass in `apps/worker` that
   runs MRP in the background using the same `tradocraft-mrp` runner and planning lock.

**Consequences.**

- Nightly or periodic MRP runs keep proposals fresh without blocking a planner's browser session.
- Full `regenerative` runs remain available at any time to reconcile the entire company.
