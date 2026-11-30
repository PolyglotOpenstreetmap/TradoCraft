-- Shipment quantities are recorded in the stock unit. Freeze the conversion to the commercial
-- order line so invoice amounts don't depend on later edits to inventory units.
ALTER TABLE sales.order_lines
    ADD COLUMN shipped_stock_unit text,
    ADD COLUMN shipped_ordered_stock_quantity numeric(24,4),
    ADD CHECK (
        (shipped_stock_unit IS NULL AND shipped_ordered_stock_quantity IS NULL)
        OR (shipped_stock_unit IS NOT NULL AND shipped_ordered_stock_quantity IS NOT NULL
            AND shipped_ordered_stock_quantity > 0)
    );

-- An older shipped line carries its stock unit, so a same-unit order can be reconstructed.
-- Different-unit historical shipments carry no record of their original conversion.
WITH historical_basis AS (
    SELECT p.order_line_id, min(p.unit) AS stock_unit
    FROM delivery.delivery_note_lines p
    JOIN delivery.delivery_notes n ON n.id = p.delivery_note_id
    WHERE n.status = 'shipped'
    GROUP BY p.order_line_id
    HAVING bool_and(p.unit IS NOT NULL) AND min(p.unit) = max(p.unit)
)
UPDATE sales.order_lines o
SET shipped_stock_unit = o.unit, shipped_ordered_stock_quantity = o.quantity
FROM historical_basis b
WHERE b.order_line_id = o.id AND b.stock_unit = o.unit AND o.quantity > 0;
