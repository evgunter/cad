---
id: production-view-blankers-four-copies-with-four-rules
kind: issue
title: Three guards read test-only code by their own rules, and raw_door_census reads nothing after a file's first gated module
status: open
opened: 2026-10-19
priority: P3
cost: M
---

## What remains (cut 2026-12-24, tracker clean-up)

`test_utils::source::test_only_extents` (`crates/test-utils/src/source.rs`)
now answers which items of a file a test-only `cfg` gates, each cut at its
own extent. Three guards still decide it by their own rules:

- **`crates/profile/tests/raw_door_census.rs`** (`gates_on_test`,
  `test_module_starts_at`): the one with a hole, below.
- `crates/topo/src/tier3_tests.rs`, the closure beside
  `check_4_and_the_rim_route_their_second_order_reading_through_the_one_walk`:
  the literal `#[cfg(test)]` alone.
- `crates/topo/src/policy_lane.rs`, `origin_census::production` and its
  `test_only`: the shared extent under its own reader of the `cfg`.

`offer_rows.rs`'s `without_test_modules`, the fourth, is gone.

## Merged from `the-raw-door-census-reads-nothing-after-a-files-first-gated-module` (2026-12-24)

`test_module_starts_at` takes a file's test region to run from its first
gated `mod` block to the END OF THE FILE. The review of PR 6985 counted 93
`src/` files with production code after that point, about 105k lines that
`no_production_source_writes_a_vertex_table` never reads, and planted a
writer there that stayed green: `let _ = ProfileLoop::new(v);` after the
last gated module of `crates/topo/src/census.rs`.

**Owed:** the three call `test_only_extents`, and the planted writer stays
as a row of the raw-door census.
