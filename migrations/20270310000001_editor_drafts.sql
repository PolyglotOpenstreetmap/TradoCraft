CREATE TABLE core.editor_drafts (
    company_id uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES core.users(id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('ticket_reply', 'ticket_note', 'kb_article', 'quotation_remarks')),
    record_id uuid NOT NULL,
    revision uuid NOT NULL,
    record_version text NOT NULL,
    -- A cleared draft keeps its revision to reject older in-flight writes.
    content jsonb,
    PRIMARY KEY (company_id, user_id, kind, record_id)
);
