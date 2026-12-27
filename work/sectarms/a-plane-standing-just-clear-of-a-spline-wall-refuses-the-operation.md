---
id: a-plane-standing-just-clear-of-a-spline-wall-refuses-the-operation
kind: issue
title: A plane that stands a few to a thousand ε clear of a bulged spline wall refuses every operation, though the wall is certified off it
status: closed
opened: 2026-12-24
closed: 2026-12-27
priority: P2
cost: E
---

A round barrel (a loft through circles of radius 1, 1.4, 1 at z = 0, 1, 2)
and a slab whose near face is upright, turned 30° round it, and stands `d`
ε further off the axis than the barrel reaches, so the two are apart. All
four operations, at each ε:

| d | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| 0.3 | the touch, built | the touch, built | the touch, built |
| 1, 3 | refuses | refuses | refuses |
| 30, 1000 | builds, apart | refuses | refuses |
| 1e6 | builds, apart | builds, apart | refuses |

The refusal is `FallbackExtentUnsupported`, "tangent or near-tangent
carriers and no crossing layer saw an event", or, from 30 ε at the two
finer ε, `GermSectionUnbuilt`: the section's search runs out of its 200,000
cells. At 3 ε that is right: the gap
is in the band. From 30 ε the two are clear, and at 1.37e-12 they still
refuse 1.4 µm apart. At 1 ε the pose is on the band's edge, and which side it
reads is rounding (at 45° it builds at 1e-6).

The poses are `builds_what_is_there_or_refuses_by_name`'s in
`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs`, which takes a
refusal or the right answer.

What is missing is a reader before the section certificates: a pair whose
wall is certified to stand off the plane, past the band, has no section, and
is answered as `ops::Evidence` answers the pairs the point-touch door glued.
The height that `geom_brep::wall_touch` halves the chart on gives that bound,
in 0.2 ms at every d tried: the certificate finds the lowest point and then
returns nothing for a wall that is clear.

## Closed

By PR 10996. Where the sweep of the section stops short, and before the wall
is read whole, `geom_brep::wall_touch::stands_clear` walks the wall's height
over the plane and answers an empty section where all of it is past twice the
band's far edge, on one side. So a slab that stands 30, 1000 or 1e6 ε clear
builds, apart, at each of the three ε (the poses named above, where a clear
one that refuses is now red). At 0.3 ε it is the touch, and at 1.1 and 3 ε it
refuses, as it should. Between one and two of the band's far edges (10 to 20 ε)
a clear wall is still left to the search.
