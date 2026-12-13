-- no-transaction
-- The unique index behind messages_id_record_key (adopted as that constraint by 20270316000003), built
-- without blocking reads and writes. Its own migration with the directive above and one statement:
-- CREATE INDEX CONCURRENTLY cannot run inside a transaction. If this fails halfway, PostgreSQL
-- leaves an INVALID index of this name: drop it and run again.
CREATE UNIQUE INDEX CONCURRENTLY messages_id_record_key
    ON chatter.messages (id, company_id, record_kind, record_id);
