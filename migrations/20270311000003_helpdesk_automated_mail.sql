ALTER TABLE helpdesk.articles
    ADD COLUMN auto_submitted boolean NOT NULL DEFAULT false;

ALTER TABLE core.mail_outbox
    ADD COLUMN auto_generated boolean NOT NULL DEFAULT false;
