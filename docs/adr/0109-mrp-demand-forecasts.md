# 0109 — MRP demand forecasts

**Status:** Proposed (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) plans only against confirmed sales
orders and open production orders. For long-lead-time purchased components or make-to-stock
subassemblies, waiting for a confirmed customer order leaves insufficient time to procure or build.

**Decision.** Add company-scoped product demand forecasts in `tradocraft-mrp` and feed them into
the planning engine.

1. **Forecast table & API.** Add `mrp.forecasts` (`id`, `company_id`, `product_id`, `period_start`,
   `period_end`, `quantity`, `notes`, `created_by`, `updated_at`), with CRUD endpoints under
   `/mrp/forecasts` (gated by `production.read` / `production.write` or `purchasing.read` /
   `purchasing.write`, matching ADR 0091).
2. **Demand consumption.** Forecast windows `[period_start, period_end]` for the same product
   cannot overlap (enforced on write / by exclusion constraint), or each confirmed sales order is
   allocated to at most one matching forecast (earliest window first) so an order on a boundary
   date (such as January 7) never reduces two forecasts at once. Within the matched window,
   confirmed sales-order demand consumes the forecast quantity (`remaining_forecast = max(0,
   forecast.quantity - allocated_sales_qty)`), and only the unconsumed remainder is added as a
   requirement on `period_start`.
3. **Pegging.** Unconsumed forecast demand appears in `engine::PegKind::Forecast` so planners can
   distinguish forecast-driven proposals from confirmed order-driven proposals.

**Consequences.**

- Planners can pre-order long-lead-time materials ahead of confirmed sales orders without inflating
  `safety_stock` permanently.
- Confirmed orders automatically eat into the forecast rather than stacking on top of it.
