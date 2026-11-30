ALTER TABLE kb.document_revisions
    ADD COLUMN customer_shareable boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT customer_shareable_requires_publication
        CHECK (NOT customer_shareable OR published_at IS NOT NULL);
