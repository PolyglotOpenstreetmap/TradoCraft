-- Automation rules that react to ticket links (A9, ADR 0076).

ALTER TABLE helpdesk.automation_rules
    DROP CONSTRAINT IF EXISTS automation_rules_trigger_check,
    ADD CONSTRAINT automation_rules_trigger_check
        CHECK (trigger IN ('created', 'updated', 'customer_replied', 'linked')) NOT VALID;
