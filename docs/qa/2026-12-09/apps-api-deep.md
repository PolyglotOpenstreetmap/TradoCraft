# Qodo review: apps/api (deep)

- Date: 2026-12-09
- Commit reviewed: `143f5ad12deb0f51aa6af1febc02879bb5e5b6e4` (branch `feat/supplier-calendar-screen`)
- Scope: `apps/api`
- Mode: `--full --deep`
- Reviewed as a partial tree (only the scope was submitted), so findings about missing files or build failures may be artifacts: marked `needs-check`.

## Findings

### Integration tests cannot compile

- Level: action_required · Correctness
- Location: `apps/api/tests/common/idp.rs:15-17`
- Status: dismissed (key files skipped by the CLI as secrets; present in repo)

`common::idp` embeds three RSA test keys with `include_str!`, but the corresponding PEM fixtures are missing from the new test tree. Rust resolves those paths at compile time, so integration tests that import `common` cannot build even when they never use the mock identity provider.

### Parallel starts can seed twice

- Level: remediation_recommended · Reliability
- Location: `apps/api/src/lib.rs:259-261`
- Status: fixed (710c4f5)
- Resolution: `seed_if_empty` and `load_extra_seed` take a transaction-level advisory lock (`tradocraft.dev_seed`), so parallel starts seed one after the other; test `a_second_seed_repairs_a_missing_configurator_and_parallel_starts_seed_once`.

`seed_if_empty` checks the company count before opening the seed transaction and does not serialize competing initializers. When two servers start against the same empty demo database, both can pass the check and attempt to insert the same fixed dataset instead of having the later server skip seeding.

### Demo setup silently skips seed files

- Level: remediation_recommended · Reliability
- Location: `apps/api/src/lib.rs:302-303`
- Status: fixed (710c4f5)
- Resolution: `load_extra_seed` propagates directory-entry and metadata errors instead of dropping them.

`load_extra_seed` drops errors from directory entries with `e.ok()` and treats failed metadata lookups as non-files with `is_file()`. If the directory opens but a file cannot be enumerated or inspected, startup can report a successful load without ever attempting to read that SQL file.

### Slow tests can miss locking regressions

- Level: remediation_recommended · Reliability
- Location: `apps/api/tests/mrp.rs:693-694`
- Status: fixed (710c4f5)
- Resolution: New `common::wait_for_blocked` polls `pg_stat_activity` until the request is blocked on the lock; replaces the fixed sleeps/timeouts in mrp, baseline, csv_import, inventory and review_fixes.

The contention tests in `mrp.rs`, `baseline.rs`, `csv_import.rs`, `inventory.rs`, and `review_fixes.rs` use fixed delays or task timeouts rather than verifying that the request reached the held database lock. If the request starts late, it can run after the holder commits and produce the expected result without ever exercising the lock wait or concurrent-write branch.

### Opt-out test can watch the wrong lock

- Level: remediation_recommended · Reliability
- Location: `apps/api/tests/mail_merge_opt_outs.rs:519-519`
- Status: fixed (710c4f5)
- Resolution: The advisory-lock poll is now limited to this test's database.

`an_opt_out_committed_during_confirmation_refuses_the_mailing` treats any ungranted advisory lock on the PostgreSQL server as evidence that its own confirmation request has reached the register lock. If another test is waiting on an advisory lock, this test can commit the opt-out before confirmation reaches the register and still pass without testing the concurrent recheck.

### Slow runs can fail token reuse tests

- Level: remediation_recommended · Reliability
- Location: `apps/api/tests/helpdesk_graph.rs:624-625`
- Status: fixed (710c4f5)
- Resolution: The test no longer waits on the clock: a token with `expires_in` 120 is always due for renewal, a 3599 s one is reused.

`tokens_are_reused_renewed_and_replaced` gives the token a one-second reuse window and runs two mail-processing passes against the real clock. If those passes take more than a second under load, correct token renewal breaks the assertion that the second pass reused the token.

### PDF tests pass without rendering

- Level: remediation_recommended · Reliability
- Location: `apps/api/tests/api.rs:258-260`
- Status: fixed (710c4f5)
- Resolution: `common::typst_available` fails the PDF tests when `typst` is missing and `CI` is set; locally they still skip.

The quotation, product-picture, and report tests return normally when they cannot start `typst`. If the renderer is absent or its configured path is broken, the runner marks those tests as passed without exercising the PDF endpoints or checking their output.

### Mail test accepts the wrong agent

- Level: informational · Correctness
- Location: `apps/api/tests/helpdesk_mail.rs:110-110`
- Status: fixed (710c4f5)
- Resolution: The test asserts the mail ends with `is handled by <owner's display name>.` and holds no placeholder.

`the_mail_has_the_placeholders_filled_in_and_goes_through_the_outbox` only rules out the exact text `handled by .` instead of checking the owner set by the preceding automation action. A message naming the wrong person or containing the literal `{agent}` placeholder still satisfies the test.

### A failed demo seed is never retried

- Level: remediation_recommended · Reliability
- Location: `apps/api/src/lib.rs:274-276`
- Status: fixed (710c4f5)
- Resolution: Same fix as the first finding: configurators are topped up on every start and extra seed files are recorded in `core.extra_seed_files` (migration 20270318000001).

`seed_if_empty` commits the demo company before calling `seed_configurators`, and `main` runs `load_extra_seed` only when `seed_if_empty` reports that it created the company. If the configurator import or any `EXTRA_SEED_DIR` file fails, startup aborts after the company is committed, so the next start skips the unfinished configurator import or remaining SQL files even after the original error is corrected.

