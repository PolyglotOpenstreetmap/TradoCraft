-- no-transaction
-- The unique index behind tickets_id_company_key (adopted as that constraint by 20270316000001), built
-- without blocking reads and writes. Its own migration with the directive above and one statement:
-- CREATE INDEX CONCURRENTLY cannot run inside a transaction. If this fails halfway, PostgreSQL
-- leaves an INVALID index of this name: drop it and run again.
CREATE UNIQUE INDEX CONCURRENTLY tickets_id_company_key
    ON helpdesk.tickets (id, company_id);
