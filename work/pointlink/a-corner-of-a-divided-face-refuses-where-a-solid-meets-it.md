---
id: a-corner-of-a-divided-face-refuses-where-a-solid-meets-it
kind: issue
title: Where a plane's face comes to one vertex as two faces and one is a horn there, every operation refuses
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
---

Left of it: **a corner beside a horn**. An operand has two faces of one plane that
meet at one vertex (`beside_an_arc` of
`crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs`), and one of them is
a horn there: its two edges leave along one ray and bend apart. In the three
scenes of `a_corner_at_a_horns_vertex_refuses` all six operations refuse
`Escalated`, "whether a corner is straight or folds back on itself is undecided".

The other scene, a wedge through the corner, builds in all six
(`a_wedge_across_the_vertex_of_two_faces_builds`). Its cause was another: a line
that a face of `a` holds, read at its two ends by two vertices
(`a-pair-reads-a-solid-by-one-of-its-vertices-at-a-point`).

## The cause, by run

`Star::walk` refuses at the vertex of `a`, before any pair is read. The corner is
the slab's top between the arc of `through` and the other member's edge.
`sector_shape` asks of the two tangents whether the corner is straight or folds
back, and takes no bends. It folds back, and the face is the horn between the
edges, of no width to first order. `link::tied`, given the same two edges with
their bends, answers `Tie::AtStart` in all three scenes.

- It needs no divided face. A prism on a lone cusp, which no boolean made, refuses the
  same in all six operations against a prism that stands on its tip.
- `topo::split` of the scene's `a` by a plane through the vertex refuses the same
  (`SliverSector`), at each of six slopes.
- With the walk asking `link::tied` at that refusal, and holding an `AtStart` corner as a
  sector with no direction inside it, all eighteen operations of the three scenes give
  the right volume (the common part taken by hand from the profiles; `b − a` is empty in
  the first two).
- That is not enough for a cusp at large. Where a prism on a lone cusp
  and another share a length of the upright edge there, the operations end in
  `LineMaterialUnread`, or, with `b` first, in
  `ClassificationInvariant` ("every sheet of a line cone abstains …"), and the second is
  given with or without the change. And `b − a` of the prism on the tip ends in "a fate
  cut's end is no contact of the dropped face".

## By reading

- It is not the P0's. `Star::undivided` of PR 11970 (at 9077329c3e5) does not ask
  whether a corner folds back, and `sides_passed` has a horn pass no side. That serves the
  split. The Boolean still takes `Star::walk` there, for the pierce and for two vertices,
  so the draft does not change the scenes.
- `Pinches` has no answer yet for a crossing or an overlap along a horn's ray
  (`boolean/pinch.rs`, *Not yet*).

## Done

When the six operations of each of the three scenes build with the volumes that the
row's comments give, or refuse with a sentence that is not a kernel bug's.
