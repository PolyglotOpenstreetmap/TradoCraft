-- Inventory integrity (QA 2026-12-09): company-scoped references, reversal consistency, a race in
-- the stock setup guard, and reservations that are consumed in full.

-- Targets of the composite (company_id, id) keys below. id is already unique, so these cannot fail.
-- Their indexes were built without blocking writes by 20270314900001-3; this only adopts them.
ALTER TABLE inventory.warehouses ADD CONSTRAINT warehouses_company_id_id_key UNIQUE USING INDEX warehouses_company_id_id_key;
ALTER TABLE inventory.locations  ADD CONSTRAINT locations_company_id_id_key UNIQUE USING INDEX locations_company_id_id_key;
ALTER TABLE inventory.lots       ADD CONSTRAINT lots_company_id_id_key UNIQUE USING INDEX lots_company_id_id_key;

-- The composite keys are added NOT VALID so that new and changed rows are checked at once without
-- failing the upgrade of an installation that already holds a mixed row. They are validated by
-- 20270315000005 (a separate file, so that the locks taken here are released first); one that finds
-- old bad rows stays NOT VALID with a warning, to be validated after the rows are corrected
-- (ALTER TABLE ... VALIDATE CONSTRAINT ...). The single-column keys stay.
ALTER TABLE inventory.locations
    ADD CONSTRAINT locations_company_warehouse_fkey
    FOREIGN KEY (company_id, warehouse_id) REFERENCES inventory.warehouses (company_id, id) NOT VALID;
ALTER TABLE inventory.stock_moves
    ADD CONSTRAINT stock_moves_company_from_location_fkey
    FOREIGN KEY (company_id, from_location_id) REFERENCES inventory.locations (company_id, id) NOT VALID,
    ADD CONSTRAINT stock_moves_company_to_location_fkey
    FOREIGN KEY (company_id, to_location_id) REFERENCES inventory.locations (company_id, id) NOT VALID,
    ADD CONSTRAINT stock_moves_company_lot_fkey
    FOREIGN KEY (company_id, lot_id) REFERENCES inventory.lots (company_id, id) NOT VALID;
ALTER TABLE inventory.stock_balances
    ADD CONSTRAINT stock_balances_company_location_fkey
    FOREIGN KEY (company_id, location_id) REFERENCES inventory.locations (company_id, id) NOT VALID,
    ADD CONSTRAINT stock_balances_company_lot_fkey
    FOREIGN KEY (company_id, lot_id) REFERENCES inventory.lots (company_id, id) NOT VALID;
ALTER TABLE inventory.serial_stock
    ADD CONSTRAINT serial_stock_company_location_fkey
    FOREIGN KEY (company_id, location_id) REFERENCES inventory.locations (company_id, id) NOT VALID;
ALTER TABLE inventory.reservations
    ADD CONSTRAINT reservations_company_location_fkey
    FOREIGN KEY (company_id, location_id) REFERENCES inventory.locations (company_id, id) NOT VALID,
    ADD CONSTRAINT reservations_company_lot_fkey
    FOREIGN KEY (company_id, lot_id) REFERENCES inventory.lots (company_id, id) NOT VALID;

-- A reversal undoes exactly the move it names: same company, product, quantity, lot and serial unit,
-- from and to swapped. (Checked on insert only; the ledger is append-only.)
CREATE FUNCTION inventory.check_reversal() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    o inventory.stock_moves%ROWTYPE;
BEGIN
    SELECT * INTO o FROM inventory.stock_moves WHERE id = NEW.reversed_of;
    IF NOT FOUND
       OR o.company_id <> NEW.company_id
       OR o.product_id <> NEW.product_id
       OR o.quantity <> NEW.quantity
       OR o.from_location_id <> NEW.to_location_id
       OR o.to_location_id <> NEW.from_location_id
       OR o.lot_id IS DISTINCT FROM NEW.lot_id
       OR o.serial_unit_id IS DISTINCT FROM NEW.serial_unit_id
       OR o.reversed_of IS NOT NULL
    THEN
        RAISE EXCEPTION 'a reversal must undo exactly one move that is not itself a reversal'
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER stock_moves_check_reversal BEFORE INSERT ON inventory.stock_moves
    FOR EACH ROW WHEN (NEW.reversed_of IS NOT NULL)
    EXECUTE FUNCTION inventory.check_reversal();

-- The guard looked for moves without excluding a move posted at the same time: the foreign key of
-- a new move only takes a key-share lock on the product, which a non-key update does not conflict
-- with. Lock the product row for update first, which waits for moves in flight to commit, and look
-- afterwards (the statement takes a fresh snapshot); a move that starts later waits for this update.
CREATE OR REPLACE FUNCTION inventory.guard_product_stock_setup() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.tracking IS DISTINCT FROM OLD.tracking OR NEW.unit IS DISTINCT FROM OLD.unit THEN
        PERFORM 1 FROM products.products WHERE id = OLD.id FOR UPDATE;
        IF EXISTS (SELECT 1 FROM inventory.stock_moves WHERE product_id = OLD.id) THEN
            RAISE EXCEPTION 'tracking and unit of % cannot change: it has stock moves', OLD.code
                USING ERRCODE = 'check_violation';
        END IF;
    END IF;
    RETURN NEW;
END $$;

-- A reservation consumed in full keeps the quantity it last held (the application never zeroes it),
-- but the comment on the table allows it to reach zero: only an active row must hold something. Validated by 20270315000005.
ALTER TABLE inventory.reservations DROP CONSTRAINT reservations_quantity_check;
ALTER TABLE inventory.reservations
    ADD CONSTRAINT reservations_quantity_check CHECK (quantity > 0 OR (quantity = 0 AND status <> 'active')) NOT VALID;
