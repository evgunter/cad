---
id: a-screw-wall-meets-a-cone-on-its-axis
kind: unit
title: A thread's wall meets a coaxial cone, so a chamfered end and a countersunk mouth can be threaded
status: dispatched
opened: 2026-12-26
priority: P1
cost: H
branch: finethread/cone
---

A chamfered bolt end and a countersunk mouth refuse
(`PairRefusalSite::ScrewStand`) where the cone reaches the thread's wall. A
cone that touches only the plane of the thread's end is served, as anything
past an end is.

The curve is known in advance. A cone of slope `k` about the axis, `r = r0 +
k h`, meets the wall point of section radius `rho(u)` at the one height
`h(u) = (rho(u) - r0) / k`. On the crest and on the root `rho` is constant, so
the curve is a row of the chart, as a square plane's is. On a flank it runs
slantwise over the chart, at the height `h(u)`: the height that the section
itself climbs, `z(u)`, turns the point about the axis by the lead's
`omega (h - z)`, and is no part of where on the chart it is.

## What stands

`geom_brep::screw_stand::cone_stand` says how a wall stands to a cone: clear,
or in which curves they meet, each with its run of the section, what it leaves
the wall by at each end, the sine that the two cross at and the turns that it
makes, on both nappes. `fitted_spiral` fits a curve and proves what it is off.
Sides of lines and of arcs are both served.

**No Boolean asks it yet.** `screw_stand` answers `Untold` of a cone, and the
gate refuses the pair as before. Its readers act on `Clear` and on a reading
in the band, so a cone's answer there would change bodies that are served
today; it goes in with the gate.

What `cone_stand` refuses by name (`ConeUnserved`): a cone beside the axis or
leaning; one through a corner of the section in the plane that the thread ends
in, or along a side there; one that is a cylinder to within the tolerance; a
wall that comes to the axis; a curve of more than a turn, with the angle that
would do (`a-cone-close-to-a-threads-axis-winds-its-cut-past-a-turn`).

## Landing order

Each lands alone, and the gate refuses until the fifth.

1. The curve, its bound and the stand (above).
2. **The volume and area of a wall with slanted ends**, closed in `u` from
   `h(u)` and not from the fitted carrier. It waits for the shape of a side
   on the branch `finethread/holed-wall`.
3. **The curve as the section of the pair**: its carrier, its image on the
   wall (`v(u)`) and its `Projected` image on the cone, certified, and the
   contact of the two faces along it. It needs the first and not the second.
4. **Edge meetings**: the spiral against the thread's edges, which are
   helices, against the cone's seam, which at a flank's own angle lies nearly
   along it, and against the circles that the cone meets a crest and a root
   cylinder in. They read `h(u)`, and not the carrier.
5. **The gate opens**: `screw_stand` gives a cone's answer, the refusal says
   `ConeUnserved`'s words, and a chamfered bolt and a countersunk tapped hole
   are cut in both hands, with the volume in closed form. A second cut across
   a spiral edge is served or refuses by name.
6. **After the cut**: mesh, STEP both ways, split and moved bodies.

**Review: dual, letter H.**
