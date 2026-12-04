ALTER TABLE sales.quotations
    ADD COLUMN source_quotation_number text,
    ADD COLUMN imported_source jsonb,
    ADD CONSTRAINT quotations_import_origin_check CHECK (
        (source_quotation_number IS NULL AND imported_source IS NULL)
        OR (revision = 1 AND source_quotation_number IS NOT NULL AND imported_source IS NOT NULL)
    ),
    ADD UNIQUE (company_id, source_quotation_number);
