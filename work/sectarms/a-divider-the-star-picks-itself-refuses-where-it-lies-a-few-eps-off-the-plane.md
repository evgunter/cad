---
id: a-divider-the-star-picks-itself-refuses-where-it-lies-a-few-eps-off-the-plane
kind: issue
title: A box cut by a plane tilted a few eps refuses: the star splits a straight corner at its bisector and escalates on that direction
status: open
opened: 2026-12-24
priority: P0
cost: E
---

A box 2 × 2 × 3, cut across its middle by a plane tilted by a few ε (normal
`(a, 0, 1)`), refuses for `a` of 1, 2, 3 and 5 ε, and builds at 0, 0.3, 9
and 30 ε. It does so at ε 1e-6, 1e-9 and 1e-12 alike:
`SliverSector { reading: Escalated }` on `EntersRead::Enters`, with a
margin of `1.5·a`. A loft whose wall bulges widest at the cut refuses the
same way where the plane is 3 to 9 ε from the widest place, from the split
and, as `Escalated { decision: Coincidence(SectorSide, Moot) }`, from the
boolean on both sides (a square barrel, half-widths 1, 1.4, 1.4, 1 at
z = 0, 1, 2, 3).

**Why.** The plane crosses the edge squarely, so nothing about the solid is
in doubt. The vertex the crossing leaves has a straight corner on each
face, up the edge and down it, and `Star::walk` cuts a straight corner at
`n × b̂`, square to the edge
(`crates/geom-brep/src/sector_shape.rs`, `corner_shape`). That direction is
the kernel's own choice, and here it lies a few ε off the plane, where its
side reads in the band and is refused
(`crates/topo/src/splitting/neighborhood.rs`, `bound_reading`).

**A way.** `sector_shape`'s docs say that any interior direction with both
sub-angles under a half-turn serves. So a divider whose side reads in band
of the datum can be drawn again, away from the datum's trace in the face
(45° toward either edge, say), and its side is then a definite one. The star
is shared, so one change serves both engines.
