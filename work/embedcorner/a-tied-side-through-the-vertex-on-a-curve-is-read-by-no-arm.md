---
id: a-tied-side-through-the-vertex-on-a-curve-is-read-by-no-arm
kind: issue
title: A tied side presented as a side through the vertex on a curved edge (Zero::Through on a curve) is read by no arm of the tie reading
status: open
opened: 2026-12-06
priority: P3
cost: E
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
