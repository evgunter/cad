---
id: an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact
kind: issue
title: An edge that a closed form reads within the band hands on no bound, so it keeps no fact that it lies on the other face's surface: almost every edge on a cone
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

From PR 10438 (2026-12-24). Tier 3 keeps that an edge's image on one face lies
on the other face's surface (`Tier3Facts::on_surface`) only where both of its
distances are certified bounds over the whole span and sum to within ε: the
image's from the carrier, and the carrier's from the surface
(`geom_brep::OffBy::sum_within`). A check that says only "within the band" is a
`Pass`, and no sum that holds one is within ε. Two places hand on a `Pass` for
almost every edge that is no spline:

- **The carrier's distance**: `within_band::stages`
  (`crates/geom-brep/src/within_band.rs:191`) answers a closed form's
  constant, and a line's two ends against a plane, with `OffBy::Pass`.
- **The image's distance**: `off_by::image_off`
  (`crates/geom-brep/src/off_by.rs:98`) reads a `Pcurve::Projected` row and no
  other. A cone's section is stored as `FocalSection` and a ruling as
  `Harmonic`, so both are a `Pass`.

So on a cone no edge that was looked at keeps the fact. **Measured by the
cones' lane** on `1374f1ebfd9`, ε 1e-12: 12 bodies of two cones through one
apex refuse `Departure` at the shared edge. They were `Embedded` on
`8bcd6333d9c`, whose rule took each distance within ε alone, so that the two
could stand two ε apart.

The same lane saw a third limit: on a ruling that two cones share, limb 2 does
hand on a bound, but one of 0.53 ε to 0.998 ε, which leaves a second distance
little. It stops at the first round that clears the band.

## What to build

A bound where the closed form has one. The nearest is the line: its two ends
against a plane are read as intervals already
(`edge_nurbs::line_plane_end`), and its height is affine, so the wider of the
two bounds it. A row's own closed-form envelope read at `Interval` would do for
the image, as a projected row's does (`pcurve_cache::projected::image_distance`).
The conic's constants are decided at the body's scalar, so they need their
reading at `Interval` first.

Neither is known to be enough for a body: each edge needs both of its
distances. The cones' lane is freeing its bodies another way, with no fact.

## A body it is enough for (EMBEDGATE, 2026-12-29)

A circle on a sphere, where only the carrier's distance is missing: two balls that
cross, one with a 270° corner at each end of the shared arc. Three bodies of one
`sweep` test refuse `Departure` on main `549f255621d` for want of this fact, and
all three are `Embedded` once `within_band::stages`' closed form hands on limb 2's
bound too (a scratch change). The at-rest gate refuses the first of them, so it
waits on this: `work/embedgate/two-balls-refuse-across-their-circle-where-ones-seam-ends-on-it.md`,
P1, has the trace.
