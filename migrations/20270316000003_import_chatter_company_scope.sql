-- Import jobs and chatter attachments must stay inside one company (QA 2026-12-09). Their foreign
-- keys only checked that the file or the note exists. They become composite keys, as in
-- production.division_members.
--
-- Rows that already break the rule are repaired first. The API never wrote such rows, so on a
-- normal installation these statements change nothing. The keys are added NOT VALID and
-- validated at the end; new and changed rows are checked from the moment they exist.

-- Import jobs: the uploaded file is of the job's company. A job keeps its history without the
-- file, so a foreign file is cleared, not the job.
-- (The unique indexes adopted here were built without blocking by 20270314900008-9.)
ALTER TABLE core.import_files ADD CONSTRAINT import_files_id_company_key UNIQUE USING INDEX import_files_id_company_key;
UPDATE core.import_jobs j SET file_id = NULL
 WHERE file_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM core.import_files f WHERE f.id = j.file_id AND f.company_id = j.company_id);
ALTER TABLE core.import_jobs
    DROP CONSTRAINT import_jobs_file_id_fkey,
    ADD CONSTRAINT import_jobs_file_company_fkey
        FOREIGN KEY (file_id, company_id) REFERENCES core.import_files (id, company_id)
        ON DELETE SET NULL (file_id) NOT VALID;
ALTER TABLE core.import_jobs VALIDATE CONSTRAINT import_jobs_file_company_fkey;

-- Chatter files: a note a file is linked to is a note of the same company and record. A file
-- linked to a note of another record goes back to "uploaded, not posted" (message_id empty), where
-- the clean-up job removes it; deleting the note then no longer takes it along.
ALTER TABLE chatter.messages
    ADD CONSTRAINT messages_id_record_key UNIQUE USING INDEX messages_id_record_key;
UPDATE chatter.message_files f SET message_id = NULL
 WHERE message_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM chatter.messages m
                    WHERE m.id = f.message_id AND m.company_id = f.company_id
                      AND m.record_kind = f.record_kind AND m.record_id = f.record_id);
ALTER TABLE chatter.message_files
    DROP CONSTRAINT message_files_message_id_fkey,
    ADD CONSTRAINT message_files_message_record_fkey
        FOREIGN KEY (message_id, company_id, record_kind, record_id)
        REFERENCES chatter.messages (id, company_id, record_kind, record_id)
        ON DELETE CASCADE NOT VALID;
ALTER TABLE chatter.message_files VALIDATE CONSTRAINT message_files_message_record_fkey;
