-- Helpdesk rows that point at a team or a ticket must belong to the same company as the row that
-- points (QA 2026-12-09). The foreign keys so far only checked that the target exists. They become
-- composite (id, company_id) keys, as in production.division_members.
--
-- Rows that already break the rule are repaired first: a team that belongs to another company is
-- cleared (the ticket, mailbox or setting falls back to "no team"), a link between tickets of
-- other companies is removed, and an article takes the company of its ticket. The API never wrote
-- such rows, so on a normal installation these statements change nothing.
--
-- The new keys are added NOT VALID, so the big tables are not scanned under a heavy lock; the next
-- migration validates them. New and changed rows are checked from here on.

-- Targets of the composite keys; their indexes were built without blocking by 20270314900006-7.
ALTER TABLE helpdesk.teams   ADD CONSTRAINT teams_id_company_key UNIQUE USING INDEX teams_id_company_key;
ALTER TABLE helpdesk.tickets ADD CONSTRAINT tickets_id_company_key UNIQUE USING INDEX tickets_id_company_key;

-- Teams: the company default, the team of a ticket and the routing team of a mailbox.
UPDATE helpdesk.settings s SET default_team_id = NULL
 WHERE default_team_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM helpdesk.teams t WHERE t.id = s.default_team_id AND t.company_id = s.company_id);
UPDATE helpdesk.mailboxes m SET team_id = NULL
 WHERE team_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM helpdesk.teams t WHERE t.id = m.team_id AND t.company_id = m.company_id);
UPDATE helpdesk.tickets k SET team_id = NULL
 WHERE team_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM helpdesk.teams t WHERE t.id = k.team_id AND t.company_id = k.company_id);

ALTER TABLE helpdesk.settings
    DROP CONSTRAINT settings_default_team_id_fkey,
    ADD CONSTRAINT settings_default_team_company_fkey
        FOREIGN KEY (default_team_id, company_id) REFERENCES helpdesk.teams (id, company_id) NOT VALID;
ALTER TABLE helpdesk.tickets
    DROP CONSTRAINT tickets_team_id_fkey,
    ADD CONSTRAINT tickets_team_company_fkey
        FOREIGN KEY (team_id, company_id) REFERENCES helpdesk.teams (id, company_id) NOT VALID;
-- Deleting a team still only clears the team of the mailbox, not its company.
ALTER TABLE helpdesk.mailboxes
    DROP CONSTRAINT mailboxes_team_id_fkey,
    ADD CONSTRAINT mailboxes_team_company_fkey
        FOREIGN KEY (team_id, company_id) REFERENCES helpdesk.teams (id, company_id)
        ON DELETE SET NULL (team_id) NOT VALID;

-- Ticket links: both ends belong to the company of the link.
DELETE FROM helpdesk.ticket_links l
 WHERE NOT EXISTS (SELECT 1 FROM helpdesk.tickets t WHERE t.id = l.source_id AND t.company_id = l.company_id)
    OR NOT EXISTS (SELECT 1 FROM helpdesk.tickets t WHERE t.id = l.target_id AND t.company_id = l.company_id);
ALTER TABLE helpdesk.ticket_links
    DROP CONSTRAINT ticket_links_source_id_fkey,
    DROP CONSTRAINT ticket_links_target_id_fkey,
    ADD CONSTRAINT ticket_links_source_company_fkey
        FOREIGN KEY (source_id, company_id) REFERENCES helpdesk.tickets (id, company_id)
        ON DELETE CASCADE NOT VALID,
    ADD CONSTRAINT ticket_links_target_company_fkey
        FOREIGN KEY (target_id, company_id) REFERENCES helpdesk.tickets (id, company_id)
        ON DELETE CASCADE NOT VALID;

-- Bundles are one level deep and a duplicate points at a real original (see the header of
-- 20270221000001): the unique indexes only limit one side, so the other side is checked here. The
-- advisory lock serialises two links written at the same time, which could otherwise each pass.
CREATE FUNCTION helpdesk.ticket_links_check_shape() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.kind NOT IN ('bundle', 'duplicate') THEN
        RETURN NEW;
    END IF;
    PERFORM pg_advisory_xact_lock(hashtextextended('helpdesk.ticket_links:' || NEW.company_id::text, 0));
    IF EXISTS (SELECT 1 FROM helpdesk.ticket_links l
                WHERE l.kind = NEW.kind AND l.id <> NEW.id
                  AND (l.target_id = NEW.source_id OR l.source_id = NEW.target_id)) THEN
        RAISE check_violation USING MESSAGE = CASE NEW.kind
            WHEN 'bundle' THEN 'a bundle is one level deep: a child cannot be a parent'
            ELSE 'a duplicate cannot be the original of another ticket' END;
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER ticket_links_check_shape
    BEFORE INSERT OR UPDATE OF kind, source_id, target_id ON helpdesk.ticket_links
    FOR EACH ROW EXECUTE FUNCTION helpdesk.ticket_links_check_shape();

-- Articles: the company is always the company of the ticket, also when the article moves to
-- another ticket (a merge) or someone writes the company directly. The key below stops a ticket
-- from changing company while it has articles.
UPDATE helpdesk.articles a SET company_id = t.company_id
  FROM helpdesk.tickets t
 WHERE t.id = a.ticket_id AND a.company_id <> t.company_id;
DROP TRIGGER articles_set_company ON helpdesk.articles;
CREATE TRIGGER articles_set_company BEFORE INSERT OR UPDATE OF ticket_id, company_id ON helpdesk.articles
    FOR EACH ROW EXECUTE FUNCTION helpdesk.articles_set_company();
ALTER TABLE helpdesk.articles
    ADD CONSTRAINT articles_ticket_company_fkey
        FOREIGN KEY (ticket_id, company_id) REFERENCES helpdesk.tickets (id, company_id)
        ON DELETE CASCADE NOT VALID;
