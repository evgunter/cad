---
id: a-wall-along-a-curved-rim-is-missed-from-the-other-operands-side
kind: issue
title: On a flat face, a piece whose edge lies along one operand's curved rim can miss the wall there, where the region lost across it was the other operand's
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-piece-that-arrives-after-the-region-beside-it-was-lost-misses-its-wall]
---


Left by the unit that cured it on straight edges.

A piece's border is found along any line that two members' edges share, where the
two overlap over a length (`runs_beside`,
`crates/editor-core/src/names/borders.rs`). On a curved edge only a lost region that
bordered a kept face along that very edge at its step is found.

So two arcs of one circle that belong to two members can miss a wall as straight
edges did, silently. No shape that shows it is pinned. The straight shapes of
`emit_union_borders` (`a_wall_along_a_rim_…`, `a_boss_flush_with_a_holes_rim_…`),
bent, are where to look first.

What is in the way: two arcs within the band about a touch read as one line though
they meet at a point (`crate::touch_arc` in topo), so a germ along two arcs does not
by itself say that they share a length.

## Read 2026-12-26 (nothing run)

Where the miss is: one arm of `runs_beside`
(`crates/editor-core/src/names/borders.rs`). For `EdgeCarrier::Curved` and
`EdgeCarrier::Unread` with a line that is no `Line::Seam` it answers `Ok(false)`
outright, a decided "not beside", so no refusal follows and the miss is silent.
On a `Line::Seam` the curved carrier is read with the same `runs_beside_as` that
a straight one uses, so the overlap test for arcs exists already.

The same arm covers a carrier that places no point (a spline). So a spline rim
shared by two members can miss its wall in the same way, which the title does not
say. On a seam a spline takes the lineage's word instead.

Next step: a print of how often that arm is reached over the naming suites, by
carrier, gives a shape to pin before the arm is changed.
