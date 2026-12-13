-- no-transaction
-- The unique index behind price_zones_company_id_id_key (adopted as that constraint by 20270315000004), built
-- without blocking reads and writes. Its own migration with the directive above and one statement:
-- CREATE INDEX CONCURRENTLY cannot run inside a transaction. If this fails halfway, PostgreSQL
-- leaves an INVALID index of this name: drop it and run again.
CREATE UNIQUE INDEX CONCURRENTLY price_zones_company_id_id_key
    ON pricing.price_zones (company_id, id);
