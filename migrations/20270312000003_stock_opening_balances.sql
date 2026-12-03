-- An imported opening balance is a single immutable adjustment per product and location.
CREATE UNIQUE INDEX stock_moves_opening_balance_key
    ON inventory.stock_moves (company_id, product_id, to_location_id)
    WHERE kind = 'adjustment' AND reason = 'opening_balance';
