-- Price list integrity (QA 2026-12-09): a zone keeps a language under concurrent deletes, and the
-- group tree has no cycles.

-- Serialise the commit-time check per zone: each check locks the zone row first, so a second
-- transaction that deleted another language waits for the first to commit and then sees what is
-- really left (the query takes a fresh snapshot).
CREATE OR REPLACE FUNCTION pricing.check_price_list_zone_has_language() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    zone uuid;
BEGIN
    IF TG_TABLE_NAME = 'price_list_zones' THEN
        zone := NEW.id;
    ELSE
        zone := OLD.price_list_zone_id;
    END IF;
    PERFORM 1 FROM pricing.price_list_zones WHERE id = zone FOR NO KEY UPDATE;
    IF FOUND AND NOT EXISTS (SELECT 1 FROM pricing.price_list_zone_languages WHERE price_list_zone_id = zone)
    THEN
        RAISE EXCEPTION 'a price list zone needs at least one language' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END $$;

-- Moving a group below one of its own descendants would cut both off from the roots. Inserts cannot
-- make a cycle (a new group has no children). The price list row is locked so that two moves that
-- are harmless alone cannot together close a loop. Rows that already loop are left alone.
CREATE FUNCTION pricing.check_price_list_group_acyclic() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM pricing.price_lists WHERE id = NEW.price_list_id FOR NO KEY UPDATE;
    IF EXISTS (
        WITH RECURSIVE up (id) AS (
            SELECT NEW.parent_id
            UNION
            SELECT g.parent_id FROM pricing.price_list_groups g JOIN up ON g.id = up.id
            WHERE g.parent_id IS NOT NULL
        )
        SELECT 1 FROM up WHERE id = NEW.id
    ) THEN
        RAISE EXCEPTION 'a price list group cannot be moved below itself' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER price_list_groups_acyclic BEFORE UPDATE OF parent_id ON pricing.price_list_groups
    FOR EACH ROW WHEN (NEW.parent_id IS NOT NULL)
    EXECUTE FUNCTION pricing.check_price_list_group_acyclic();
