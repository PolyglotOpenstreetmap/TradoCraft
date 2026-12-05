# 0104 — MRP lead times from routing operations and work-centre calendars

**Status:** Proposed (extends [ADR 0091](0091-material-requirements-planning.md) and
[ADR 0063](0063-work-centres-routings-and-operations.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) computes a built product's
`order_date` by subtracting `products.lead_time_days` in calendar days from `need_date`. It ignores
the active BOM revision's routing operations (setup + run minutes per unit) and the work centres'
opening hours and closures ([ADR 0063](0063-work-centres-routings-and-operations.md)). As a result,
large builds or builds spanning weekends and work-centre closures are planned to start too late,
while products with short routings and a conservative static `lead_time_days` are started too early.

**Decision.** Extend `tradocraft-mrp` to derive manufacturing lead time from the active BOM
revision's routing and work-centre calendars when a routing is present.

1. **Routing-based backward scheduling.** When a manufactured product has an active BOM revision
   with one or more routing operations, `engine` computes `order_date` by walking the routing
   operations **backwards** from `need_date` using each operation's work-centre `Calendar`
   (working-hour blocks and closure ranges from `production::schedule::Calendar`).
   - Operation duration is `setup_minutes + ceil(run_minutes_per_unit * proposal_qty)` (matching
     `production::schedule`).
   - Operations are scheduled sequentially in reverse order: the last operation finishes by the end
     of the last working day on or before `need_date`, and each preceding operation finishes no later
     than the start of its successor (sharing the same day if working minutes remain).
   - `order_date` is the start date of the first operation. If that falls before `today`, the
     proposal is clamped to `today` and flagged `late`, consistent with ADR 0091.
2. **Fallback to `lead_time_days`.** Products with an active BOM that has no routing operations
   continue to use `products.lead_time_days` in calendar days.
3. **Pure engine boundary.** `crates/mrp/src/engine.rs` remains pure (no database, no clock).
   `crates/mrp/src/run.rs` loads the active BOM routings and referenced work-centre calendars in the
   same repeatable-read snapshot and passes them into `engine::Item`. `production::schedule` exposes
   a pure backward-scheduling helper (or `Calendar` day-capacity primitives) so forward release
   scheduling and MRP backward scheduling share one calendar definition.
4. **Infinite capacity.** Consistent with `production::schedule`, MRP routing lead-time calculation
   uses infinite capacity (other orders' load is not subtracted). Finite-capacity sequencing stays
   on the planning board ([ADR 0090](0090-work-centre-planning-board.md)).

**Consequences.**

- Manufacturing proposals reflect batch size (`proposal_qty`), setup times, weekends, and
  work-centre closures without requiring manual maintenance of `lead_time_days`.
- Changing a work centre's hours or adding a closure immediately affects the next MRP run.
- Because `order_date` depends on `proposal_qty`, component requirements placed on `order_date`
  automatically shift earlier for larger batches.
