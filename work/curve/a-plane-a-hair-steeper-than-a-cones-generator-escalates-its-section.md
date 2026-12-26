---
id: a-plane-a-hair-steeper-than-a-cones-generator-escalates-its-section
kind: issue
title: A plane within about 1e-6 of a cone's generator, on the ellipse side, escalates: the ellipse closes a thousand kilometres off and its centre form has no digits near the part
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Filed by `shell/open-conic` (2026-12-24).

A plane tilted off a cone's generator cuts a hyperbola on one side and an
ellipse on the other. On a cone a metre high at ε 1e-9:

- exactly on the generator, and within what the band reads as parallel
  across the reach, the section is a parabola and builds;
- on the hyperbola side every tilt asked builds (1e-8, 1e-6, 1e-3);
- on the ellipse side 1e-3 builds, and 1e-6 and 1e-8 escalate
  `Coincidence(Section, Moot)` at `geom::CarrierRead::Straddle`, every op,
  both orders. The enclosure there runs from rounding to about 3e-8 m.

The ellipse's semi-axis is a metre over the tilt. It is held as an
`Ellipse`, whose points near the part are a sum of terms that long.

The open conic's arc needs no centre: it is anchored at the vertex and is
exact to rounding there whichever sign the tilt has
(`intersect/conic_arc.rs`, a section decided a parabola is minted as the
conic it is). An ellipse that reaches out of the region is one arc over it
like the other two, and the same quadratic holds it.

P3: typed, undecided and said so, at a tilt nobody draws on purpose. A
part turned by a computed angle meets it by rounding only if it is off by
more than the band.
