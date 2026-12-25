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

**Met on a loft** (2026-12-24): a side of a loft's lower section, `0.5 ± 0.01` m
long, has the direction `[0.96, 1.04]` along itself, and its far end reads `± 0.04`
about the corner where every member's is. The census of two copies of the loft left
four contacts open for it. That is cured where it is read
(PR 10798, and `beside-a-corner-found-first-the-walk-refuses-where-the-corner-is-the-answer`),
since the walk has no need of the end's place, and the direction is as wide as it
was. Narrowing the chord by the stored line's direction did not help there: it
makes the direction exact, and the far end stays as wide, because the vertex and
the length are the box's own.

**What would close it.** The edge's certified image on the wall says which way
it runs in the wall's chart. A direction read off that image, with the bound the
certificate already gives, would be handed out by the same door.
