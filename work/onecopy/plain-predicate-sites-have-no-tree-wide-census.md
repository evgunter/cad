---
id: plain-predicate-sites-have-no-tree-wide-census
kind: issue
title: Plain predicate sites (literals at k_stats doors, and names passed through wrappers) have no tree-wide check that no two readers share a name
status: closed
opened: 2026-11-10
closed: 2026-12-24
priority: P3
---


Filed by the ONECOPY `onecopy/funnel-bundles` lane, at the FULL review of PR 6723 (F4).

## What

PR 6723 put every crate's row bundles in one registry (`geom::rows`, `geom_brep::rows`, `topo::rows`, `sweep::rows`). editor-core's `every_predicate_name_is_minted_once_tree_wide` (`crates/editor-core/tests/every_predicate_name_is_minted_once.rs`) walks their rosters together.

A predicate name minted as a **plain site** is in no roster:
- a string literal at a `k_stats` door;
- a name a wrapper passes through: `geom_core::period::TurnRows::exact` / `::bounded` (`crates/geom-core/src/period.rs`), the name `topo::props::role_walk` and `topo::Settle`'s predicates take (`crates/topo/src/props.rs`, `crates/topo/src/props/settle.rs`), and `half_angle::RootSlack`'s `row` (`crates/geom-brep/src/half_angle.rs`).

Two readers spelling one such name merge their samples in the `k_stats` stream and under one ledger row of `docs/predicate-dimension-audit.md`, and nothing goes red.

The partial answers today are per crate:
- the `predicate_census` rosters: `crates/sweep/tests/recourse_roster.rs`, `crates/profile/tests/recourse_roster.rs`, `crates/topo/tests/recourse_roster.rs`, and geom-brep's `ladder.rs` / `curve_face/rows.rs`;
- `crates/geom-core/tests/flagged_census.rs`, which checks that a door cites a ledger row.

None of them checks one name across two crates' readers. PR 6715 (roster-reach) adds geom and geom-core rosters.

## What closing it takes

Feed the plain sites the census already reads into editor-core's tree-wide test. It is named for the question so they can join it. Then refuse a name two readers spell, unless the ledger says they are one reading. Read the per-crate censuses' output rather than walking the sources a second time.

## Two notes from the confirm review of PR 6723

Both are non-gating and are to be closed with this row.

- **N1:** the `types` lists each registry hands
  `geom_core::rows::consts_outside_registry` are hand-kept. A new bundle
  type left out of its crate's list escapes the "no bundle const outside
  the `row_registry!` block" check. Derive them instead, for instance
  from the types that implement `fn names`.
- **N2:** editor-core's `only_a_registry_mints_a_two_row_turn_bundle`
  matches the text `TurnRows::registered(`, so an import alias (`use
  geom_core::period::TurnRows as T;` then `T::registered(`) slips past
  it. Read the call through the census's path resolution, or make the
  door unreachable outside a registry by type.

## Closed (2026-12-24, tracker clean-up): moot

A predicate name is now a variant of a closed enum (`geom_core::decisions!`, `crates/geom-core/src/decision.rs`), and every `k_stats` door takes `N: Names`; its key is `<crate>::<Enum>::<Variant>` (`work/ciw/census-decided-names-are-a-closed-type.md`, PRs 10061 and 10065). The crates' `recourse_roster.rs` files and `predicate_name_coverage.rs` are deleted, and `test_utils::source::predicate_census` has no caller outside its own tests. A literal at a door no longer compiles, two readers share a key only by naming one variant, and `scripts/gates/decision-enums-named-once.sh` refuses a repeated enum name. The registries N1 and N2 speak of are gone too.
