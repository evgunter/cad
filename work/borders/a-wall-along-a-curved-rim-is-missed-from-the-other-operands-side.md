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

A piece's border is found along any line that two members' edges share, and the two
faces' half-edges say on which side the lost region lies (`runs_beside`,
`crates/editor-core/src/names/borders.rs`). On a curved edge neither is read. Only a
lost region that bordered a kept face along that very edge at its step is found, and
the side is not asked.

So two arcs of one circle that belong to two members can miss a wall as straight
edges did, silently. No shape that shows it is pinned. The straight shapes of
`emit_union_borders` (`a_wall_along_a_rim_…`, `a_boss_flush_with_a_holes_rim_…`),
bent, are where to look first.

What is in the way: two arcs within the band about a touch read as one line though
they meet at a point (`crate::touch_arc` in topo), so a germ along two arcs does not
by itself say that they share a length. And a closed edge has no first end by which
to read which way it runs.
