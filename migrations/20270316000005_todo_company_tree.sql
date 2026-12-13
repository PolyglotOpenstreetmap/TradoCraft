-- A to-do tree stays in one company (QA 2026-12-09). check_parent() only looked up from a
-- sub-item to its parent; moving a root with sub-items to another company passed and left the
-- sub-items behind. The trigger now also looks down: a root cannot change company while it has
-- sub-items. (The parent_id and company_id columns of an existing tree are not rewritten.)
CREATE OR REPLACE FUNCTION todo.check_parent() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    p todo.items%ROWTYPE;
BEGIN
    IF NEW.parent_id IS NOT NULL THEN
        SELECT * INTO p FROM todo.items WHERE id = NEW.parent_id;
        IF NOT FOUND THEN
            RAISE foreign_key_violation USING MESSAGE = 'the parent item does not exist';
        END IF;
        IF p.company_id <> NEW.company_id THEN
            RAISE check_violation USING MESSAGE = 'the parent item belongs to another company';
        END IF;
        IF p.parent_id IS NOT NULL THEN
            RAISE check_violation USING MESSAGE = 'sub-items cannot have sub-items';
        END IF;
        IF EXISTS (SELECT 1 FROM todo.items WHERE parent_id = NEW.id) THEN
            RAISE check_violation USING MESSAGE = 'an item with sub-items cannot become a sub-item';
        END IF;
    END IF;
    IF TG_OP = 'UPDATE' AND NEW.company_id <> OLD.company_id
       AND EXISTS (SELECT 1 FROM todo.items WHERE parent_id = NEW.id AND company_id <> NEW.company_id) THEN
        RAISE check_violation USING MESSAGE = 'an item with sub-items cannot move to another company';
    END IF;
    RETURN NEW;
END $$;
