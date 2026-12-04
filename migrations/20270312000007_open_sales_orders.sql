ALTER TABLE sales.orders
    ALTER COLUMN quotation_id DROP NOT NULL,
    ADD COLUMN source_order_number text,
    ADD COLUMN imported_customer jsonb,
    ADD CONSTRAINT orders_origin_check CHECK (
        (quotation_id IS NOT NULL AND source_order_number IS NULL AND imported_customer IS NULL)
        OR (quotation_id IS NULL AND source_order_number IS NOT NULL AND imported_customer IS NOT NULL)
    ),
    ADD UNIQUE (company_id, source_order_number);

CREATE VIEW sales.order_customer_snapshots AS
SELECT o.id AS order_id, o.company_id, q.number AS quotation_number,
       CASE WHEN q.id IS NOT NULL THEN q.customer_vat_number ELSE o.imported_customer->>'vat_number' END AS vat_number,
       COALESCE(q.customer_street, o.imported_customer->>'street') AS street,
       COALESCE(q.customer_postal_code, o.imported_customer->>'postal_code') AS postal_code,
       COALESCE(q.customer_city, o.imported_customer->>'city') AS city,
       COALESCE(q.customer_country_code::text, o.imported_customer->>'country_code') AS country_code,
       COALESCE(q.customer_language::text, o.imported_customer->>'language') AS language
FROM sales.orders o
LEFT JOIN sales.quotations q ON q.id = o.quotation_id AND q.company_id = o.company_id;
