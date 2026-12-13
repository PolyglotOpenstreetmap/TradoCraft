-- A staff opt-out names the person who recorded it (QA 2026-12-09). The API always sets it; the
-- check keeps a later write from leaving an opt-out nobody can answer for. Rows written before
-- this check cannot be given an author afterwards, so the check is NOT VALID: it applies to every
-- new and changed row and leaves those old rows as they are.
ALTER TABLE crm.mailing_opt_outs
    ADD CONSTRAINT mailing_opt_outs_staff_recorded_by
        CHECK (source <> 'staff' OR recorded_by IS NOT NULL) NOT VALID;
