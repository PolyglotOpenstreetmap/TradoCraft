ALTER TABLE helpdesk.sla_notice_settings
    ADD COLUMN ack_answer_id uuid REFERENCES helpdesk.prepared_answers(id) ON DELETE SET NULL,
    ADD COLUMN breach_answer_id uuid REFERENCES helpdesk.prepared_answers(id) ON DELETE SET NULL;
