---
id: a-ring-through-a-cylinders-wall-unites-and-then-refuses-its-names
kind: issue
title: a full ring united with a cylinder it passes through builds and then refuses for a name: a seam whose two faces hold the same member faces
status: dispatched
opened: 2026-12-23
priority: P0
cost: M
design: true
branch: borders/ring-through-a-wall
---

Measured on main `312541cf0e` through the Python door, release build, ε 1e-9.

## Witness

A mug and its handle, the handle written as a whole ring: a cylinder of
radius 40 mm and height 90 mm, united with a torus of major radius 25 mm
and minor radius 5 mm, standing upright and centred on the wall at
(40, 0, 45). After 3.8 s:

> name emission failed: no naming rule covers this construction; the
> recipe and its result are sound: edge 9v3 is a union seam whose two
> faces hold the same member faces. There is no way through yet

The kernel's union succeeds, and the person gets no body. An elbow of
the same ring whose ends stop inside the wall unites and is named, which
is the way round it today.

## Where

`SeamSidesShape::InsideOneParent`, raised at
`crates/editor-core/src/names/emit_union.rs:2521` and worded at
`crates/editor-core/src/names/emit.rs:565`: "one parent the fold holds as
two faces meeting along an edge off every member edge, which no rule
names". Not traced: which face the two sides are (the ring's part outside
the wall or the wall itself), and whether the edge is one the union
should have left between two faces of one surface at all. Settle that
first. If the edge should not be there, the fix is the union's; if it
should, naming owes it a rule.

## Done when

The witness evaluates, its names survive a change of the ring's radius,
and the other shapes that reach `InsideOneParent` are listed.
