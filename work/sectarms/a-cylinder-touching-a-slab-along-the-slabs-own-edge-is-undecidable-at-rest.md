---
id: a-cylinder-touching-a-slab-along-the-slabs-own-edge-is-undecidable-at-rest
kind: issue
title: A cylinder on its side touching a slab along the slab's own edge unions right, and the census of the result is undecidable
status: open
opened: 2026-12-26
priority: P1
cost: M
---

A cylinder of radius 1 and height 2 stands beside a slab whose near face is
tangent to it along a line. Where the slab's near face runs past the line on
both sides, the union is two solids, and its census is clear. Where the slab
ends on the line, so that its own vertical edge lies on the cylinder's wall,
the union is right too: two solids, the volume, and three records (the edge
with the wall, and the edge with each rim). `validate_pseudomanifold` over
those records then answers `CensusUndecidable` (`MayOverlap`) for the
cylinder's wall and flat ends against the slab's near face and its end face.

Measured at ε 1e-9, with the plane turned by 30° about the cylinder's axis.
The barrel's rows have the slab (`slab(30.0, 1.0, (0.0, 3.0))` in
`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs`).

Nothing built is wrong. What is lost is that a right body cannot be certified
at rest.

The cause, as far as it is traced: the near face and the end face both end on
the touch line, so no direction parts either from the wall. The records name
the edge, and the edge is the slab's: `stands_on::touches_as_recorded` reads
what a record says of the *wall's* boundary on a plane, and the wall has no
edge there. The reading of a face beside a spline wall's point touch
(`point::clear_beside_touch`) does not serve either, because both faces run
into the near part.

What would read it: the wall is on one side of the near face's plane and meets
it on one ruling, in closed form, so the near face meets the wall on its own
edge alone. The end face leaves that ruling along the plane's normal, away
from the axis, so it does as well.
