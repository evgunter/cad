---
id: main-red-sweep-aggregation-guard-refuses-vrev-acceptance-sets-own-module
kind: issue
title: main red: sweep's aggregation guard refuses vrev_acceptance_set.rs declaring its own reversal_contract module
status: closed
opened: 2026-12-02
closed: 2026-12-02
pr: 8034
branch: strut/aggregation-red-reversal-contract
---


`sweep::all every_suite_file_is_aggregated` (slow set; it runs on a PR
whose diff edits `crates/sweep/tests/all.rs`, and every night) fails on
origin/main since the surface-reversal merge
(`bb9a80ed70`, `review fixes: one home for the reversal contract`):

> a suite declares a module of its own, which compiles that file once
> per declaring suite inside this one binary:
> ["vrev_acceptance_set.rs: mod reversal_contract;"]

`crates/sweep/tests/vrev_acceptance_set.rs` (`mod reversal_contract`,
~:19) mounts `crates/geom/tests/reversal_contract/mod.rs` by `#[path]`
inside the suite. That is check 3 of
`test_utils::source` (`every_suite_file_is_aggregated`'s rule "No suite
file declares a module of its own", `source.rs` ~:1326). Declaring it at
`tests/all.rs`'s root by `#[path]` instead trips check 2 (every `#[path]`
line in `all.rs` is counted as a suite mount), and the helper's `//!`
header rules out an inline `include!`. So the fix is a choice of where
the shared contract lives (a helper tree under `sweep/tests/`, or a
`test-utils` item), not a one-line move.

Reached by PR 7924's gate, which edits `all.rs`; not caused by it.

## Closed

PR 8034. `crates/sweep/tests/reversal_contract/mod.rs` is a helper
module of sweep's `tests/all.rs` (a plain `mod`, no `#[path]` in
`all.rs`) that mounts `geom`'s `tests/reversal_contract/mod.rs` and
re-exports `assert_reversal_contract`, the shape
`crates/geom/tests/exact_q/mod.rs` already uses for `geom-core`'s
oracle. `vrev_acceptance_set.rs` says `use crate::reversal_contract::…`
and declares no module of its own. The contract keeps its one home in
`geom`, and the guard is unchanged.
