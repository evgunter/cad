---
id: main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support
kind: issue
title: Main red: profile's raw_door_census names sixteen lines of sweep's test_support fixtures (a vertex table written by hand)
status: closed
opened: 2026-12-05
priority: P2
closed: 2026-12-24
pr: 10419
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
same question `work/ciw/the-raw-door-census-reads-nothing-after-a-files-first-gated-module.md`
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

## Closed by PR 10419 (2026-12-24, SCALAR)

The census does know the `test-support` cfg. It did not find it on `sweep`'s declaration, where an `#[allow(…)]` over
several lines stands between the cfg and the `mod`. It reads whole attributes now, and the row is green.
