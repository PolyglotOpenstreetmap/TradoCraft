-- Validate the composite keys of the previous migration; this only needs a light lock, so reads
-- and writes go on while the existing rows are checked.
ALTER TABLE helpdesk.settings     VALIDATE CONSTRAINT settings_default_team_company_fkey;
ALTER TABLE helpdesk.mailboxes    VALIDATE CONSTRAINT mailboxes_team_company_fkey;
ALTER TABLE helpdesk.tickets      VALIDATE CONSTRAINT tickets_team_company_fkey;
ALTER TABLE helpdesk.ticket_links VALIDATE CONSTRAINT ticket_links_source_company_fkey;
ALTER TABLE helpdesk.ticket_links VALIDATE CONSTRAINT ticket_links_target_company_fkey;
ALTER TABLE helpdesk.articles     VALIDATE CONSTRAINT articles_ticket_company_fkey;
