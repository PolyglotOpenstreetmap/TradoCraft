# 0102 — Import: skipping rows by condition, and a rule for duplicate keys

**Status:** Accepted (extends [ADR 0067](0067-data-import-framework.md) and
[ADR 0100](0100-import-translations-zone-prices-price-list-items.md))

**Context.** Exports of other systems often hold rows that must not be imported: records marked as
archived or removed, rows without a name, test entries. They also repeat a key now and then (two
versions of one record, the newest last). So far the only way out was to edit the file in a
spreadsheet before importing it, and every repeated key was an error that stopped the whole run.

**Decision.** A run (and a saved mapping) carries two more settings. Everything else of ADR 0067
stays: all or nothing, dry run first, the same engine for every entity.

1. *Conditions that skip rows.* `filters` is a list of `{column, op, value}`: `column` is a column
   of the **file** (its header, compared trimmed and case-insensitively like a mapping), `op` is
   `equals`, `not_equals`, `empty` or `not_empty`, and `value` is given exactly for the first two.
   A row is skipped when **any** condition holds. Cells are compared as text, trimmed and without
   regard to case; when both the cell and the value read as a boolean (`true`/`1`/`yes`,
   `false`/`0`/`no`) they are compared as booleans, so a spreadsheet `TRUE` matches `yes`. `empty`
   is an absent or blank cell; `not_equals` holds for an empty cell. A condition is checked when
   the job is created (422 for a missing or superfluous value, at most 50 conditions); a column the
   file does not have is a header error of the run that names it, found when the file is read.
2. *Duplicate keys.* `on_duplicate` is `error` (the default and the behaviour of ADR 0067: every
   repeated key is an error of its row), `first` or `last`: of the rows with the same key (the
   trimmed key columns, as the engine compares them, fixed values included) only the first or the
   last is used. Rows without a complete key stay and are reported as before.
3. *Where it happens.* Generic, in the run of a job (`tradocraft_imports::run`), for the inline
   and the worker path alike: conditions on the raw rows before binding, then binding, then the
   duplicate rule on the bound rows, then the engine. Skipped rows are therefore neither checked
   nor written, and cause no errors. The strict per-entity endpoints of ADR 0029
   (`/products/import` and the like) do not take these settings.
4. *Counting.* The job gets `skipped` (`core.import_jobs.skipped_count`): rows left out by the
   conditions or the duplicate rule. `total_rows` counts the rows that were checked.
5. *Storage.* `core.import_jobs` and `core.import_mappings` get `filters jsonb` (default `[]`) and
   `on_duplicate text` (default `error`, checked). A saved mapping restores both; requests and
   mappings without them keep working with the defaults.
6. *Screen.* The column step of the import screen has "Skip rows" (a list of conditions; the
   value of `is`/`is not` offers the distinct values of the chosen file column) and "Duplicate
   keys" (report as error / use the first row / use the last row). Both belong to what a check
   was run for, so changing them asks for a new check before Apply. The counts show the skipped
   rows.

**Consequences.** Cleaning a file before importing it is rarely needed, and an export with
repeated keys can be imported as it is. A skipped row is silent: the dry run's count of skipped
rows is how a person sees that a condition caught more than intended. Rows that the reader could
not read at all (a spreadsheet error cell, a wrong width) are reported before conditions can be
evaluated on them.
