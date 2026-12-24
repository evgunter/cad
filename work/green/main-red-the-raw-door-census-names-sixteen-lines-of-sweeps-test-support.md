---
id: main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support
kind: issue
title: Main red: profile's raw_door_census names sixteen lines of sweep's test_support fixtures (a vertex table written by hand)
status: open
opened: 2026-12-05
priority: P2
cost: E
---


Filed by ONEROUND's system-libm lane on 2026-12-05.

`profile::all raw_door_census::no_production_source_writes_a_vertex_table`
(`crates/profile/tests/raw_door_census.rs`, a slow-set source census)
fails on the merge base `6cd202bdd` (local, default ε) and on PR 8258's
hosted kernel job (run 47446607335, its "slow-set tests this diff adds
or edits" step) with the same sixteen lines: seven in
`crates/sweep/src/test_support/keyed.rs` (46, 132, 151, 304, 308, 338,
339) and nine in `crates/sweep/src/test_support.rs` (128, 1002, 1122,
1160, 1236, 1288, 1398, 2123, 2185). It reads source text, so it cannot depend on the box.

Those files are sweep's test-support fixtures, compiled into the
library under `test-support` and so read as production by a census that
does not know the feature. Either the census learns that a
`cfg(any(test, feature = "test-support"))` module is fixture code (the
same question `work/ciw/production-view-blankers-four-copies-with-four-rules.md`
asks of its region rule), or the fixtures author through the `path`
lattice. The earlier main red of this census
(`main-red-the-profile-raw-door-census-names-two-lines-of-mesh-trimmed-rs`)
was a different file and is closed.

**Red on main at `ddcc86f33b` too (2026-12-05).** Run there, executed,
it names the same sixteen sites, at main's lines there:
`crates/sweep/src/test_support/keyed.rs` 46, 132, 151, 304,
308, 338, 339 and `crates/sweep/src/test_support.rs` 128, 1059, 1179,
1217, 1293, 1345, 1455, 2180, 2242. PR 8258's hosted kernel job (run
47498182891, merged with that commit) reds on it in its slow-set step.

**Still red at `4e91ffa08` (2026-12-12),** at all three ε rows locally,
on the merge base of PR 9017 and on its heads. Its hosted PR runs are
green because it is in the slow set (`.config/nextest.toml`'s `ci`
filter): the per-PR gate runs a slow test only when the diff spells its
name or edits its file, so it reds only in the nightly and on a PR that
edits `raw_door_census.rs`.

## Merged from `the-vertex-table-census-reads-a-multi-line-attribute-as-the-end-of-the-run` (2026-12-24, tracker clean-up)

**The cause.** The census does know the feature. `gated_module_files` exempts a module declared behind a test cfg, and `attributes_above` (`crates/profile/tests/raw_door_census.rs`) collects the attributes by walking up while a line starts with `#[`. In `crates/sweep/src/lib.rs` a four-line `#[allow(...)]` stands between the `#[cfg(any(test, feature = "test-support"))]` and `pub mod test_support;` since `d5acf8b3f3`. The line above the `mod` is `)]`, so the walk stops at once and the cfg is not seen. Both are still so (read 2026-12-24).

**The fix.** `attributes_above` takes a whole attribute however many lines it spans, with a row in the census's own tests for a multi-line attribute between the cfg and the `mod`.
