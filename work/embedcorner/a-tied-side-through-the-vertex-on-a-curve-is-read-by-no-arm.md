---
id: a-tied-side-through-the-vertex-on-a-curve-is-read-by-no-arm
kind: issue
title: A tied side presented as a side through the vertex on a curved edge (Zero::Through on a curve) is read by no arm of the tie reading
status: closed
opened: 2026-12-06
priority: P3
cost: E
closed: 2026-12-06
---


## Finding

PR 8191 extends the tie reading (`tied_parted`) to a tied side that is a
curve read on through the vertex (`Zero::Curve` past it, `tied_curve`).
Ev's ruling asked for `Zero::Through` too, where the build needs it.
No measured ask needs it: on 8195's four tests and the 90-test census,
every curved tied side at a tied vertex is presented as a curve past the
vertex, and `tied_side`'s `Zero::Through` arm (8190's) reads a side
through the vertex that is straight in its chart. A curved side through
a vertex presented as `Zero::Through` would be read by that arm's
straight-side jets only where the side's own map reads it so.

## What a fix needs

A body presenting a curved edge's side through a tied vertex as
`Zero::Through`, and, if one is found, a `tied_side` arm reading it as
`tied_curve` reads a curve: two arms either side of its place at the
vertex, its jets the edge's own.

## Closed (not a gap; PR 8191's review)

The finding is misframed. `Zero::Through(s, _, w)` names a side `s` of
the presented rectangle, so it is a chart iso-line and never a general
curve. `tied_side`'s `Zero::Through` arm (`crates/topo/src/injective.rs:1984`)
reads it on `p.along_side`, which gives the surface's own jets along that side.
That side is curved in space wherever the surface is: a cylinder's circle at
`v = 0` reads its bend of 1 on both arms. PR 8191's reviewer B built that
case (`probe_a_curved_side_through_the_vertex_is_read_by_the_through_arm`,
`embedcorner/review-one-vertex-reading-b`). The reading returns the bends
`[0.9999, 1.00025]` on both arms, and `tied_parted` reads the pair apart.
A curved edge that is not an iso-line is never presented as `Zero::Through`
(`side_through`, `injective.rs:6031`, builds one only from an edge clipped along a side of the rectangle: a line, or a circle where the iso-line is one), so no arm is owed.
