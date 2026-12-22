---
id: main-red-two-sym-key-rows-find-no-retried-decision-in-their-retrying-drive
kind: issue
title: main red: two symbolic-key rows find no retried decision in their retrying drive
status: closed
closed: 2026-12-10
opened: 2026-11-29
---


Two rows of `crates/editor-core/tests/a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs` are red on main at `ffb39e17b4`, run by name on a clean checkout (and on `boxfinish/wall-roots` alike):

- `one_key_one_result_across_leaves_in_a_drive_that_retries` fails its premise at `a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs:164`: "the ladder closed a decision" (`read.retried > 0`).
- `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without` fails the same premise for its retrying document at `:247`: "the ladder closed a decision in the retrying drive".

The other 11 rows of the file are green. Neither row's own claim (one result per key; the same drive on one thread or many) is reached: the document they build to make the ladder retry no longer makes it retry. The file was last changed on 2026-11-24 (`15c20abc4a`), so the drive under it moved since. Not bisected; PR 7712 (the refute-first symbolic tier), which changes where the ladder closes, is the likeliest.

**Done when** each row's retrying document retries again (or is replaced by one that does), and both rows are green, holding their own claims.

Found by the `boxfinish/wall-roots` lane (PR 7724) while sorting its differential's reds.

## Closed

Nightly 47756289266 (2026-12-07): both rows PASS at all three ε rows, and neither is pinned red. `editor-core::all a_nodes_result_at_the_symbolic_scalar_is_its_keys::one_key_one_result_across_leaves_in_a_drive_that_retries` ran in jobs 146462502693 (default ε), 146462502770 (1e-12) and 146462502802 (1e-6). `::two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without` ran in jobs 146462502664 (default ε), 146462502688 (1e-12) and 146462502802 (1e-6). Their premise `retried > 0` (`a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs:187, 276`) holds again. PR 8382 (`boxfinish/retry-rows`, commit `3fc95623d0`) moved both rows onto the angle-spelled pad, whose tangent gaps the ladder closes. Why the old fixture stopped retrying stays with `work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`.
