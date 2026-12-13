-- Validate the keys and the check added NOT VALID by 20270315000001 and 20270315000004. Kept apart
-- so that the locks of those migrations are released first; validation only needs a light lock, so
-- reads and writes go on while the existing rows are checked. A constraint that finds old bad rows
-- stays NOT VALID with a warning, to be validated after the rows are corrected.
DO $$
DECLARE
    c record;
BEGIN
    FOR c IN
        SELECT conrelid::regclass AS tbl, conname FROM pg_constraint
        WHERE contype = 'f' AND NOT convalidated
          AND (connamespace = 'inventory'::regnamespace
               OR conname IN ('zone_prices_company_zone_fkey', 'customer_terms_company_zone_fkey',
                              'price_list_zones_company_zone_fkey', 'purchase_orders_company_supplier_fkey',
                              'supplier_products_company_supplier_fkey', 'supplier_closures_company_supplier_fkey'))
    LOOP
        BEGIN
            EXECUTE format('ALTER TABLE %s VALIDATE CONSTRAINT %I', c.tbl, c.conname);
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE WARNING '% on % holds rows of another company: left NOT VALID, correct the rows and validate it',
                c.conname, c.tbl;
        END;
    END LOOP;

    BEGIN
        ALTER TABLE inventory.reservations VALIDATE CONSTRAINT reservations_quantity_check;
    EXCEPTION WHEN check_violation THEN
        RAISE WARNING 'reservations_quantity_check on inventory.reservations: old rows hold a negative quantity, or zero while active: left NOT VALID, correct the rows and validate it';
    END;
END $$;
