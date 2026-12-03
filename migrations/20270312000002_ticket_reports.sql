ALTER TABLE reports.reports
    DROP CONSTRAINT reports_object_check,
    ADD CONSTRAINT reports_object_check
        CHECK (object IN ('customer', 'quotation', 'order', 'product', 'stock', 'ticket'));
