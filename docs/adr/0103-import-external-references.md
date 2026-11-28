# 0103 — External references: keep the ids of another system and match imports on them

**Status:** Accepted (extends [ADR 0067](0067-data-import-framework.md) and
[ADR 0100](0100-import-translations-zone-prices-price-list-items.md))

**Context.** A company that moves from another system imports its records once and then often
again: a corrected export, the history (old orders, prices) that names records by their old ids, a
second source that is merged in. The old system's ids are the only stable link between those
files: codes are renamed during the migration, two old records may become one, and the old system
may never have had a usable code at all. People also want to see the old id on a record to answer
"what was this called before?".

**Decision.**

**1. Storage.** `core.external_refs (id, company_id, entity, record_id, source, external_id,
created_by, created_at)`, unique on `(company_id, entity, source, external_id)` and indexed on
`(company_id, entity, record_id)`. `entity` is the importable entity's key (`products`,
`customers`), `source` a short label of the other system chosen by the admin (trimmed, 1–64
characters), `external_id` the id there (trimmed, 1–200). A record may hold any number of
references, of one source or several; an id of a source names at most one record of an entity per
company. The references are per company even where the records are shared master data (products,
customers): each company migrates from its own system. `record_id` is no foreign key (the
entities live in their own tables); products and customers are deactivated, never deleted, so a
reference does not dangle. Should a record be gone anyway, an import treats its reference as
absent and replaces it.

**2. Opt-in per entity.** `Importable::EXTERNAL_REFS` (default false) and the hook
`Importable::keys_of(ids)` (the current key of records by id; the default answers None, which
makes matching on external ids unavailable). Products and customers opt in and implement the hook.
`ImportDescription.external_refs` tells the admin screen.

**3. Reserved fields.** For an entity that opts in, a mapping (and a file without a mapping) may
use two fields that are not columns of the entity: `external_id` (usually a file column) and
`external_source` (usually a fixed value, ADR 0100). They go together: a mapping with only one of
them is refused (422), and so is either field for an entity that does not opt in. The engine
handles them for every entity alike; the entity's `plan_row` never sees a difference.

* A row with an `external_id` needs an `external_source` (a row error otherwise); a row without an
  `external_id` has no reference.
* After a row created or updated a record, and also when the record was unchanged, the reference
  is stored with the record's id (one `external_ref`/`created` audit event with the job and the
  file format, like the record's own event). A reference that already names the same record is
  left as it is.
* A reference that names a **different** record is an error of the row (`external_id X-1 of
  legacy already belongs to another product (P-100)`): it is never moved silently. The dry run
  reports it like any other row error. The same reference twice in one file is an error too.
* The stored references the file names are locked (`FOR UPDATE`) while the run plans and writes. A
  reference stored meanwhile by another run is a conflict that makes the engine plan again
  (ADR 0067 replan).

**4. Matching (`match_on`).** A job and a saved mapping carry `match_on`: `key` (default) or
`external_id` (needs `external_id` in the mapping and an entity whose `keys_of` answers).

* `key`: rows are matched on the key columns as before; the reference is attached or checked as
  in section 3.
* `external_id`: a row whose `(external_source, external_id)` is stored is the record it names.
  **The record keeps its own key**: the key value in the file is not written (a rename is done in
  the app, not by a re-import of an old file, which would otherwise undo it). The key column is
  still required in every row, and the record's key counts for the "appears twice" check, so a
  row found by its reference and another row with the record's own code are refused. Rows whose
  reference is not stored yet, and rows without one, fall back to the key and get the reference.

**5. Read and remove.** `GET /external-refs?entity=products&record_id=…` (the entity's read
permission) lists a record's references by source and id; `DELETE /external-refs/{id}` (the
entity's write permission) removes a wrong one, with an `external_ref`/`deleted` audit event. Both
are scoped to the caller's company. The product and customer screens show a read-only "External
references" section (hidden when there are none) with a remove button for users who may edit.

**Consequences.** Re-imports and history imports line up on the old ids whatever happened to the
codes; a merge of two old records into one is two references on one record. Prior art stays as it
is: quotations keep their own `import_source`/`import_external_ref` columns (ADR 0033). Another
entity gains references by setting `EXTERNAL_REFS` and implementing `keys_of`, nothing else.
Applying a changed key through `match_on = external_id` (renaming by import) is deliberately not
supported; if it is wanted later it needs the entity to carry the key in its change and check its
uniqueness, which no generic rule can do.

**Interaction with row filters (ADR 0102).** A run works in a fixed order: the conditions skip
rows of the file first, then the duplicate rule runs on the key columns as the file writes them,
and only the remaining rows are matched (on the key or on their external reference). So a skipped
row never names an external id (it is not "a second use" of an id, and no reference is stored for
it), and `first`/`last` pick among rows with the same code in the file, not among rows that name
the same record. Two rows that reach the matching with the same reference, or that find the same
record (one through its reference, one through its code), stay errors whatever `on_duplicate` says:
the rule is about duplicate keys in the file, not about conflicting ids. A saved mapping stores
`filters`, `on_duplicate` and `match_on` independently; a save that leaves one of them out keeps
the stored value, except that a kept `match_on = external_id` falls back to `key` when the new
columns no longer map `external_id`.
