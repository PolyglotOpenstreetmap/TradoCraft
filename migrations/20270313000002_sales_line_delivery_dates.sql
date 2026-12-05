-- Per-line delivery dates on sales quotation and order lines (ADR 0107).

ALTER TABLE sales.quotation_lines
    ADD COLUMN delivery_date DATE;

ALTER TABLE sales.order_lines
    ADD COLUMN delivery_date DATE;
