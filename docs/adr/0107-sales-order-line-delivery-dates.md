# 0107 — Per-line delivery dates on sales orders

**Status:** Proposed (extends [ADR 0016](0016-order-lifecycle.md) and
[ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) notes that sales orders only carry
an order-level `promised_date` (and `order_date`). When a single order has lines with different
requested or promised delivery dates (for example, partial call-offs or phased installations), MRP
treats every line as due on the earliest order date, pulling component purchases and production
orders earlier than needed.

**Decision.** Add an optional per-line delivery date on sales order lines.

1. **Schema & API.** Add a nullable `delivery_date DATE` column to `sales.order_lines` (and
   `sales.quotation_lines` / revision snapshots so confirmed revisions preserve line dates).
   Expose `delivery_date` on sales order and quotation line DTOs.
2. **Effective date resolution.** Whenever a line's `delivery_date` is `NULL`, it inherits the
   order's `promised_date` (or `order_date` if `promised_date` is `NULL`).
3. **MRP & Delivery integration.**
   - `crates/mrp/src/run.rs` uses `COALESCE(l.delivery_date, o.promised_date, o.order_date)` per
     line when building `OrderDemand`.
   - Delivery planning ([ADR 0035](0035-delivery.md)) displays the line's effective delivery date
     when picking lines for a delivery note.
4. **UI.** Add an optional date picker per line in the Flutter and Leptos sales order (and
   quotation) line editors, showing the inherited order date as placeholder when unset.

**Consequences.**

- Existing orders with `delivery_date IS NULL` behave identically to today.
- Phased orders generate staggered MRP requirements per line without needing to split the customer
  order into multiple sales orders.
