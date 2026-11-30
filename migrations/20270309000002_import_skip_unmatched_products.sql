ALTER TABLE core.import_jobs
    ADD COLUMN skip_unmatched_products boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT import_jobs_skip_unmatched_products_entity
        CHECK (NOT skip_unmatched_products OR entity = 'zone_prices');
