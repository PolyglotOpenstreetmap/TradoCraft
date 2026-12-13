-- Price zones and suppliers are referenced within one company only (QA 2026-12-09). Composite
-- (company_id, id) keys, added NOT VALID so that new and changed rows are checked at once without
-- failing the upgrade of an installation that already holds a mixed row. They are validated by
-- 20270315000005; one that finds old bad rows stays NOT VALID with a warning, to be validated after the rows
-- are corrected. The single-column keys stay; the ON DELETE action is repeated where it is not
-- the default so that both keys agree.
-- The unique indexes were built without blocking writes by 20270314900004-5; this only adopts them.
ALTER TABLE pricing.price_zones ADD CONSTRAINT price_zones_company_id_id_key UNIQUE USING INDEX price_zones_company_id_id_key;
ALTER TABLE purchasing.suppliers ADD CONSTRAINT suppliers_company_id_id_key UNIQUE USING INDEX suppliers_company_id_id_key;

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
