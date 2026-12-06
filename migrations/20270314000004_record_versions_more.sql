-- Concurrent-edit protection (ADR 0073, roadmap D3) for suppliers, products, contacts, and opportunities.

ALTER TABLE purchasing.suppliers ADD COLUMN version bigint NOT NULL DEFAULT 1;
ALTER TABLE products.products    ADD COLUMN version bigint NOT NULL DEFAULT 1;
ALTER TABLE crm.contacts         ADD COLUMN version bigint NOT NULL DEFAULT 1;
ALTER TABLE crm.opportunities    ADD COLUMN version bigint NOT NULL DEFAULT 1;

CREATE TRIGGER suppliers_bump_version BEFORE UPDATE ON purchasing.suppliers
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
CREATE TRIGGER products_bump_version BEFORE UPDATE ON products.products
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
CREATE TRIGGER contacts_bump_version BEFORE UPDATE ON crm.contacts
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
CREATE TRIGGER opportunities_bump_version BEFORE UPDATE ON crm.opportunities
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
