---
id: census-decided-names-are-a-closed-type
kind: unit
title: decide* takes a closed decision type per crate, and the recourse rosters are deleted
status: spec
opened: 2026-12-11
priority: P4
cost: X
points: 12
design: true
refs: [8965]
branch: ciw/census-decided-names-shape
pr: 9460
---

From PR 8965 (Q7b, Ev: direction approved, no `[ev]` PR needed unless the design is unclear). `geom_core::k_stats::decide*` takes a closed decision type per crate (as `profile`'s `Gate` does) instead of `name: &'static str`, and `Indeterminate::predicate` holds that type; tests compare the variant. This implements DESIGN's recourse clause (ii), "never a lookup by predicate name". It deletes the eight `tests/recourse_roster.rs`, `crates/test-utils/tests/predicate_name_coverage.rs` and `test_utils::source::{predicate_census, roster_violations}`, and with them topo's roster. Run designers on the type's shape first (designer C's sketch: a sealed `trait Decision { fn name(self) -> &'static str }` implemented by each crate's closed enum).

**2026-12-15, the designers' pass.** One Opus and one Fable designer, one reconciliation round. They agree on the shape: a `Decision` trait and a `decisions!` macro in geom-core, a fieldless enum per door family (not per crate), and one erased `Copy` token in `Indeterminate`. They also agree on migrating behind a temporary `From<&'static str>`, crate by crate, each crate's roster deleted in its last PR. They split on whether each predicate row carries its subject words or the door's decision does. The per-module scope and that split are asked of Ev on the `[ev]` PR this row's `pr` names.
