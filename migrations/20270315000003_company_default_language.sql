-- A company's default language stays one of its configured languages (QA 2026-12-09). Checked at
-- commit, because replacing the language list deletes and re-inserts the rows before it sets the
-- default. Only changes are checked: a company that already breaks the rule is not rejected until
-- its default or its languages are touched.
CREATE FUNCTION core.check_company_default_language() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    cid uuid;
    lang text;
BEGIN
    IF TG_TABLE_NAME = 'companies' THEN
        cid := NEW.id;
    ELSE
        cid := OLD.company_id;
    END IF;
    -- Serialises with a concurrent change of the languages or the default of the same company.
    SELECT default_language INTO lang FROM core.companies WHERE id = cid FOR NO KEY UPDATE;
    IF FOUND AND NOT EXISTS (
        SELECT 1 FROM core.company_languages WHERE company_id = cid AND language = lang
    ) THEN
        RAISE EXCEPTION 'the default language of a company must be one of its languages'
            USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END $$;
CREATE CONSTRAINT TRIGGER companies_default_language_configured
    AFTER INSERT OR UPDATE OF default_language ON core.companies
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION core.check_company_default_language();
CREATE CONSTRAINT TRIGGER company_languages_keep_default
    AFTER DELETE OR UPDATE OF company_id, language ON core.company_languages
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION core.check_company_default_language();
