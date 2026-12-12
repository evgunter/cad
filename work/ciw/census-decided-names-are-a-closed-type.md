---
id: census-decided-names-are-a-closed-type
kind: unit
title: decide* takes a closed decision type per crate, and the recourse rosters are deleted
status: open
opened: 2026-12-11
priority: P4
cost: X
points: 12
design: true
refs: [8965]
---

From PR 8965 (Q7b, Ev: direction approved, no `[ev]` PR needed unless the design is unclear). `geom_core::k_stats::decide*` takes a closed decision type per crate (as `profile`'s `Gate` does) instead of `name: &'static str`, and `Indeterminate::predicate` holds that type; tests compare the variant. This implements DESIGN's recourse clause (ii), "never a lookup by predicate name". It deletes the eight `tests/recourse_roster.rs`, `crates/test-utils/tests/predicate_name_coverage.rs` and `test_utils::source::{predicate_census, roster_violations}`, and with them topo's roster, pinned red since 2026-12-03 (`work/ciw/the-source-reader-takes-a-path-attribute-spelled-in-a-string-for-a-mount.md`). Run designers on the type's shape first (designer C's sketch: a sealed `trait Decision { fn name(self) -> &'static str }` implemented by each crate's closed enum).
