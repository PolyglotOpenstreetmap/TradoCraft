-- The development extra seed files (EXTRA_SEED_DIR) that have run, so a restart runs only the
-- files that have not: a failed file is retried and a finished one is not run again.
CREATE TABLE core.extra_seed_files (
    file_name text PRIMARY KEY,
    ran_at timestamptz NOT NULL DEFAULT now()
);

-- Set once the ledger has been considered: on the first start with EXTRA_SEED_DIR, files already
-- in an existing development database are recorded without running (see load_extra_seed).
CREATE TABLE core.extra_seed_adopted (
    adopted boolean PRIMARY KEY DEFAULT true CHECK (adopted),
    at timestamptz NOT NULL DEFAULT now()
);
