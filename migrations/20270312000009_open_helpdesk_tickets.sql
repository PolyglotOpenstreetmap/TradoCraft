ALTER TABLE helpdesk.tickets
    ADD COLUMN source_ticket_number text,
    ADD COLUMN imported_source jsonb,
    ADD CONSTRAINT tickets_import_origin_check CHECK (
        (source_ticket_number IS NULL) = (imported_source IS NULL)
    ),
    ADD UNIQUE (company_id, source_ticket_number);
