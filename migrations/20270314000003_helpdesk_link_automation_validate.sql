-- Validate the expanded automation trigger constraint without blocking reads/writes.
ALTER TABLE helpdesk.automation_rules VALIDATE CONSTRAINT automation_rules_trigger_check;
