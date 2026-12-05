# 0105 — MRP supplier calendars and order days

**Status:** Proposed (extends [ADR 0091](0091-material-requirements-planning.md) and
[ADR 0031](0031-purchasing.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) offsets purchase proposals by
`lead_time_days` in calendar days from `need_date`, assuming every supplier accepts orders and
delivers on any day of the week, including weekends and supplier holidays.

**Decision.** Add optional supplier calendars and order-day rules in `tradocraft-purchasing`, and
apply them in `tradocraft-mrp`.

1. **Supplier calendar model** (schema `purchasing`, additive migration):
   - `purchasing.supplier_order_days` (or bitmask/weekday array on `purchasing.suppliers`, default
     Monday–Friday): weekdays on which orders can be placed with the supplier.
   - `purchasing.supplier_closures` (`company_id`, `supplier_id`, `starts_on`, `ends_on`,
     `reason`): inclusive date ranges when the supplier is closed (holidays, annual shutdowns).
2. **MRP date snapping.** In `crates/mrp/src/engine.rs`:
   - `need_date` (expected delivery) is snapped backwards to the nearest working day (not closed) on
     or before the requirement date if the supplier has closures or non-working delivery days.
   - `order_date` is computed by subtracting `lead_time_days` working days from the snapped
     `need_date` (avoiding non-order weekdays and closure ranges). If `order_date < today`, it is
     clamped to `today` and advanced to the next supplier working day while flagging the proposal
     `late`; an already valid future `order_date` is left unchanged. If no working day exists
     within the calendar walk limit, the MRP run fails rather than scheduling on a closed date.
3. **UI & API.** Expose supplier order days and closures in the `purchasing` API (`GET`/`PUT` on
   the supplier resource) and in the Supplier detail screen in both Flutter and Leptos.

**Consequences.**

- The migration assigns Monday–Friday `order_weekdays` to all existing suppliers, so MRP uses
  working-day lead times for items with a preferred supplier even when no custom calendar was
  configured (for example, a Monday `need_date` with a 1-day lead time moves `order_date` from
  Sunday to Friday).
- Purchase proposals no longer suggest placing orders on weekends or during known supplier
  shutdowns.
