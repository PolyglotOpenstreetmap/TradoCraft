-- Supplier order weekdays and closure ranges (ADR 0105).

ALTER TABLE purchasing.suppliers
    ADD COLUMN order_weekdays SMALLINT[] NOT NULL DEFAULT ARRAY[1, 2, 3, 4, 5]::SMALLINT[]
    CHECK (
        order_weekdays <@ ARRAY[1, 2, 3, 4, 5, 6, 7]::SMALLINT[]
        AND cardinality(order_weekdays) > 0
    );

CREATE TABLE purchasing.supplier_closures (
    id          UUID PRIMARY KEY,
    company_id  UUID NOT NULL REFERENCES core.companies(id),
    supplier_id UUID NOT NULL REFERENCES purchasing.suppliers(id) ON DELETE CASCADE,
    starts_on   DATE NOT NULL,
    ends_on     DATE NOT NULL,
    reason      TEXT NOT NULL DEFAULT '',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (ends_on >= starts_on)
);

CREATE INDEX supplier_closures_lookup
    ON purchasing.supplier_closures (company_id, supplier_id, ends_on);
