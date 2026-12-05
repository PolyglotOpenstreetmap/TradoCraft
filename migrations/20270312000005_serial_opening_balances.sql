-- Each physical unit can receive one opening balance, even if it is later moved out of stock.
CREATE UNIQUE INDEX stock_moves_serial_opening_balance_key
    ON inventory.stock_moves (company_id, serial_unit_id)
    WHERE kind = 'receipt' AND reason = 'opening_balance' AND serial_unit_id IS NOT NULL;
