---
id: a-ruling-edges-direction-is-its-walls-axis-and-is-read-off-its-two-ends
kind: issue
title: A ruling edge on a cylinder has its wall's axis for its direction, and is read on the chord between its vertices
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Left by PR 10137, whose door for a straight edge's direction
(`topo::straight_edge`) reads it off the edge's two planes. An edge between a
plane and a cylinder, or two cylinders, that is a ruling runs along the
cylinder's axis in the same way, and no vertex moves that either. The door
hands such an edge its bare chord, whose direction over a box is as wide as the
box over the edge's length.

**What it costs.** Not measured. The deletion of the box-scalar leaf switch does
not need it: `kitchen_sink#v18` and `#v19`, the leaves it stood to lose here,
certify without it, and no other document is known to need it.

**What done is.** `planes_direction` answers for a certified intersection with
a cylinder too, from its axis, or this is closed with a count that says no
leaf is lost to it.
