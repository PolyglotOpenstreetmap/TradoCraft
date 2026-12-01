-- Preserve individual reorder slots even when several items share a position.
ALTER TABLE todo.items
    ADD COLUMN order_created_at timestamptz,
    ADD COLUMN order_id uuid;
