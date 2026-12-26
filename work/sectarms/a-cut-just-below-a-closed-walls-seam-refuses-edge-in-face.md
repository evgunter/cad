---
id: a-cut-just-below-a-closed-walls-seam-refuses-edge-in-face
kind: issue
title: A cut close to a closed spline wall's seam on its low side refuses, where the same cut on the other side builds
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
---

Found by the review of PR 10212, which cut a closed spline wall across its
seam on both sides.

## What

A body bounded by a spline wall closed in `u`, less a half space whose
plane runs up the wall beside its seam, builds where the plane is on the
seam's high side and refuses on its low side:
`EdgeInFace { gap: SplineFace }`. On `topo::test_support`'s barrels (radius
1, straight and bulging), at ε 1e-9 and 1e-6, the plane `y = d`:

| `d` | subtract |
| --- | --- |
| 1e-3, 5e-3 | builds |
| -1e-3, -5e-3, -2e-2 | refuses |

Over the reviewer's random closed walls 6 of 6 refuse at -5e-3 and at
-2e-2, and 12 of 16 build on the other side. It refuses on main too, where
no cut across a seam builds. Nothing wrong is built.

## Cause

The edge asked about is the section's straight edge across the cap, from the
wall's rim to its rim, against the wall
(`topo/src/boolean/slit.rs`, `chart_crosses`). The span × spline face arm
reads an end standing on the chart's rim by the end's foot on the chart
(`geom-brep/src/curve_face/spline_face.rs`, `Pair::end_state`), and that foot
is `NurbsSurface::project_at`'s. The projection's seed is the first least of a
grid that holds both ends of each knot span, so of the seam's two equal
points it takes `u = 0`; Newton's steps are clamped to the knot rectangle,
and for a point below the seam they press against `u = 0` and stop there,
the point's distance along the wall from its foot. That is read as a foot, a
stationary one on a side, but it isn't the end's state, so the end has no
sector, and the box round the end refuses `Unsettled::Floor`.

Measured on the bulging barrel's upper rim (`NurbsSurface::project` alone):
from the point at `y = -5e-3` the seed is `u = 0` and the foot `u = 0`,
5.0e-3 off; at `y = +5e-3` the foot is `u = 7.9e-4`, 4.6e-7 off, as far as
that point is off the wall; at `y = -0.05` the seed is `u = 0.991` and the
foot is right.

A point on the high side seeds at the same place and walks into the domain,
which is why that side builds. The reach is half the seed grid's step, on
the low side of every closed channel's seam.

## Fix

Read a closed wall's foot in the cover, as the carrier image's own foot
path does (`geom-brep/src/carrier_image.rs`, `settle`): a run that ends
pressed against a seam runs again from the seam's other side, and the
nearer foot is the wall's. One home for both, and for the other callers of
`project` on a wall that may close:
`a-closed-spline-walls-projection-stops-at-its-seam` is the same stop at
`ring_path::SplineWall::foot`.

## Closed (2026-12-24)

`NurbsSurface::project` reads a foot from both sides of a seam and then asks
the surface for a nearer one, so an end just below the seam has its own foot
and the span reads its state. The cut builds on either side of the seam, to
its closed form (`sweep`, `a_half_space_beside_the_seam_leaves_its_closed_form`).
