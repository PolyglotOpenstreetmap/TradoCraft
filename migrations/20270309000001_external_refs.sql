-- External references (ADR 0103): the ids a record had in another system, so that later imports
-- can find the record again by them and people can see them on the record.

-- One id of one record in one other system. A record may hold several (two old records that were
-- merged into one), but an id of a source names one record of an entity per company.
CREATE TABLE core.external_refs (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    -- the key of the importable entity (`products`, `customers`)
    entity      text NOT NULL CHECK (btrim(entity) <> ''),
    -- the record of that entity; not a foreign key, the entities live in their own tables. Those
    -- records are deactivated, never deleted, so a reference does not dangle; an import treats a
    -- reference whose record is gone as absent and replaces it.
    record_id   uuid NOT NULL,
    -- a short label of the other system, chosen by the admin (trimmed)
    source      text NOT NULL CHECK (source = btrim(source) AND char_length(source) BETWEEN 1 AND 64),
    -- the id the record had there (trimmed)
    external_id text NOT NULL
                CHECK (external_id = btrim(external_id) AND char_length(external_id) BETWEEN 1 AND 200),
    created_by  uuid REFERENCES core.users(id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, entity, source, external_id)
);
-- The references of one record (the record's screen).
CREATE INDEX external_refs_record_idx ON core.external_refs (company_id, entity, record_id);

-- How an import finds the record of a row: by its key (default) or by its external id, falling
-- back to the key for rows whose id is not known yet.
ALTER TABLE core.import_jobs
    ADD COLUMN match_on text NOT NULL DEFAULT 'key' CHECK (match_on IN ('key', 'external_id'));
ALTER TABLE core.import_mappings
    ADD COLUMN match_on text NOT NULL DEFAULT 'key' CHECK (match_on IN ('key', 'external_id'));
