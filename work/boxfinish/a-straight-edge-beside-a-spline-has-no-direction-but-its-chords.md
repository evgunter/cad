---
id: a-straight-edge-beside-a-spline-has-no-direction-but-its-chords
kind: issue
title: A straight edge beside a spline or a spindle's sheet is read on the chord between its vertices, whose direction over a box is the box's width over its length
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`topo::straight_edge` reads a straight edge's direction off its two planes. An
edge between a plane and a spline wall that is flat along it, or a spindle's
sheet, has only one plane, and the other surface has no height in closed form
that would say which way the edge runs. Such an edge is read on its chord.

**What it costs.** At `f64` the chord's direction is worth the vertices'
rounding over the edge's length. Over a parameter box it is as wide as the ends'
boxes over the length: on an edge 1.5 m long with ends worth 1e-4, 7e-5 a
component, where every member's is exact (the arithmetic of a plane edge of
`kitchen_sink#v18`, not measured on a spline wall). No document is known to lose
a leaf to it.

**What would close it.** The edge's certified image on the wall says which way
it runs in the wall's chart. A direction read off that image, with the bound the
certificate already gives, would be handed out by the same door.
