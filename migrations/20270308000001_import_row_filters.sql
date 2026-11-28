-- Import: conditions that skip rows and the rule for rows with the same key (ADR 0102), on a job
-- (so the worker applies them) and on a saved mapping (so choosing it brings them back).

-- [{"column": "<file column>", "op": "equals|not_equals|empty|not_empty", "value": "..."}]
ALTER TABLE core.import_jobs
    ADD COLUMN filters jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(filters) = 'array'),
    ADD COLUMN on_duplicate text NOT NULL DEFAULT 'error'
        CHECK (on_duplicate IN ('error', 'first', 'last')),
    -- rows left out by the conditions or by the duplicate rule
    ADD COLUMN skipped_count integer NOT NULL DEFAULT 0 CHECK (skipped_count >= 0);

ALTER TABLE core.import_mappings
    ADD COLUMN filters jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(filters) = 'array'),
    ADD COLUMN on_duplicate text NOT NULL DEFAULT 'error'
        CHECK (on_duplicate IN ('error', 'first', 'last'));
