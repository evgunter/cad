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
`h = (rho(u) - r0) / k`. On the crest and on the root `rho` is constant, so
the curve is a row of the chart, as a square plane's is. On a flank it runs
slantwise over the chart: `v` is linear in `rho(u)` less the height that the
section itself climbs.

It was left out of the cylinder's unit because the flank's curve is no
iso-line, which everything built so far leans on:

- its carrier has to be fitted and certified, where a row or a column is a
  control row of the wall;
- its image is a general curve on both charts (`KnownLine` and
  `Pcurve::iso_row` say an iso-line);
- a wall that it cuts is no longer bounded by rows and columns, so the
  volume of a cut wall (`quad_lane::stepped_wall`) needs its slanted part.
  Over a slanted trim the wall's volume is still an integral over `u` alone,
  since `h` is a function of `u`.

`geom_brep::screw_stand` answers `Crosses` for a cone today, and a new
answer goes in there. `ScrewNet::columns_at` holds the certified reading of
the section's distance from the axis that the height needs.

**Review: dual, letter H.**
