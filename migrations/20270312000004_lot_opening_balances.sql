-- Keep one opening move per company, product, destination and lot (including untracked stock).
DROP INDEX inventory.stock_moves_opening_balance_key;
CREATE UNIQUE INDEX stock_moves_opening_balance_key
    ON inventory.stock_moves (company_id, product_id, to_location_id, lot_id) NULLS NOT DISTINCT
    WHERE kind = 'adjustment' AND reason = 'opening_balance';
