---
id: split-root-refuses-typed-a-cycle-the-taxonomy-says-panics
kind: issue
title: Body::split_root refuses typed a lineage cycle that only a kernel bug reaches
status: open
opened: 2026-12-19
priority: P3
cost: M
---


## What

`Body::split_root` (`crates/topo/src/provenance.rs:345`) refuses a
cycling lineage as `SplitLineageCycle`, and its callers carry it typed:
`BooleanError::SplitLineage` (`discard_row`, ~`discard.rs:229`;
`boolean::join`) and `NamingError::SplitLineage` (editor-core
`emit_topo`'s `fused_seam` ~`emit_topo.rs:2229` and `chase_b`
~`emit_topo.rs:2439`). A body's `SplitEdge` records are written only
inside `topo` and point only to older keys (`Provenance::SplitEdge`),
so only a kernel bug reaches that refusal. `[failure]` and
`[failure.taxonomy]` row 4 in `docs/DESIGN.md` say such a state panics,
and that a typed error for it launders the bug.

PR 9601 (`the-split-edge-lineage-walk-has-four-homes`) made the walks
it touched panic by that row (`chase_edge_until`, `material`'s
tool-edge chase), leaving `split_root`'s published refusal and its
pass-throughs as they were. So one emitter function (`name_boolean`'s
edge grouping) now panics on a cycle through `chase_edge_to_table` and
refuses typed on one through `chase_b`'s `split_root`.

## The fix

Give `split_root`'s callers the panic (`unreachable!` with the
invariant) and retire the typed variants, or record under row 0/1 why
a typed refusal is right here. Retiring `BooleanError::SplitLineage`
and `NamingError::SplitLineage` changes public enums and their
`pncad-py` tags (`split_lineage_cycle`), so weigh whether that is a
question for Ev first. `split_lineage_root` itself stays typed: a
caller may walk records it wrote.
