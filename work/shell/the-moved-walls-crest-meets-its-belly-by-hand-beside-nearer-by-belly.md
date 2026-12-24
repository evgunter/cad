---
id: the-moved-walls-crest-meets-its-belly-by-hand-beside-nearer-by-belly
kind: issue
title: shell's moved wall meets a belly with its height's own reach by hand, the selection geom-brep's nearer_by_belly is
status: open
opened: 2026-12-23
priority: P4
cost: E
---


`MovedWall`'s conic arm (`crates/topo/src/shell.rs`, the `reach` and the
pair handed to `roots_from`, ~:5431) spells what
`geom_brep`'s `curve_pair::pose::nearer_by_belly`
(`crates/geom-brep/src/curve_pair/pose.rs`, ~:2726) computes from the
same `(lo, hi)` and belly: the nearer extreme selected by
`|hi| − |lo|`, the belly met with the height's own reach
(`Real::meet_readings`). Term for term the same; the comment at the
`shell` site says so.

Nothing reads wrongly. The cost is a second copy of a selection whose
conditions (two models of one real, read only where the swing stands far
past their parting) are written at the first alone.

**Cure**: make `nearer_by_belly` reachable from `topo` (it is
`pub(crate)`) or, better, a method beside `Conic::belly_along` that
returns the pair, and call it from both. Found by PR 9973's review;
outside that unit.
