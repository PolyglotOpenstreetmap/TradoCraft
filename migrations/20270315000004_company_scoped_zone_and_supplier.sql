-- Price zones and suppliers are referenced within one company only (QA 2026-12-09). Composite
-- (company_id, id) keys, added NOT VALID so that new and changed rows are checked at once without
-- failing the upgrade of an installation that already holds a mixed row. Each is validated at the
-- end; one that finds old bad rows stays NOT VALID with a warning, to be validated after the rows
-- are corrected. The single-column keys stay; the ON DELETE action is repeated where it is not
-- the default so that both keys agree.
ALTER TABLE pricing.price_zones ADD CONSTRAINT price_zones_company_id_id_key UNIQUE (company_id, id);
ALTER TABLE purchasing.suppliers ADD CONSTRAINT suppliers_company_id_id_key UNIQUE (company_id, id);

ALTER TABLE pricing.zone_prices
    ADD CONSTRAINT zone_prices_company_zone_fkey
    FOREIGN KEY (company_id, zone_id) REFERENCES pricing.price_zones (company_id, id) NOT VALID;
ALTER TABLE crm.customer_terms
    ADD CONSTRAINT customer_terms_company_zone_fkey
    FOREIGN KEY (company_id, price_zone_id) REFERENCES pricing.price_zones (company_id, id) NOT VALID;
ALTER TABLE pricing.price_list_zones
    ADD CONSTRAINT price_list_zones_company_zone_fkey
    FOREIGN KEY (company_id, price_zone_id) REFERENCES pricing.price_zones (company_id, id) NOT VALID;

ALTER TABLE purchasing.purchase_orders
    ADD CONSTRAINT purchase_orders_company_supplier_fkey
    FOREIGN KEY (company_id, supplier_id) REFERENCES purchasing.suppliers (company_id, id) NOT VALID;
ALTER TABLE purchasing.supplier_products
    ADD CONSTRAINT supplier_products_company_supplier_fkey
    FOREIGN KEY (company_id, supplier_id) REFERENCES purchasing.suppliers (company_id, id) ON DELETE CASCADE NOT VALID;
ALTER TABLE purchasing.supplier_closures
    ADD CONSTRAINT supplier_closures_company_supplier_fkey
    FOREIGN KEY (company_id, supplier_id) REFERENCES purchasing.suppliers (company_id, id) ON DELETE CASCADE NOT VALID;

DO $$
DECLARE
    c record;
BEGIN
    FOR c IN
        SELECT conrelid::regclass AS tbl, conname FROM pg_constraint
        WHERE contype = 'f' AND NOT convalidated
          AND conname IN ('zone_prices_company_zone_fkey', 'customer_terms_company_zone_fkey',
                          'price_list_zones_company_zone_fkey', 'purchase_orders_company_supplier_fkey',
                          'supplier_products_company_supplier_fkey', 'supplier_closures_company_supplier_fkey')
    LOOP
        BEGIN
            EXECUTE format('ALTER TABLE %s VALIDATE CONSTRAINT %I', c.tbl, c.conname);
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE WARNING '% on % holds rows of another company: left NOT VALID, correct the rows and validate it',
                c.conname, c.tbl;
        END;
    END LOOP;
END $$;
