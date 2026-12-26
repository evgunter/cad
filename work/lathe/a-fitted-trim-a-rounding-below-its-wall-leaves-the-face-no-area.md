---
id: a-fitted-trim-a-rounding-below-its-wall-leaves-the-face-no-area
kind: issue
title: A cut wall whose fitted trim ends a rounding below its chart has no area, so the result has no volume
status: closed
closed: 2026-12-25
branch: lathe/area-at-the-charts-edge
opened: 2026-12-25
priority: P1
cost: E
---


Found on main (`33f0eec76`) while tracing a volume that a lofted wall lost
in `work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.

## What

A Boolean builds, and its body then has no volume: one cut spline wall
refuses with `QuadratureUnsupported`, "a quadrature enclosure with a
non-finite width or area", raised in `mean_boundary_displacement`
(`crates/geom-brep/src/props/quad/run.rs`).

**The pose**, on main at ε 1e-9:

- a unit circle of two half turns, starting at 45°, lofted at v-degree 1 to
  its own copy turned 0.4 rad about the axis through (1.05, 0, 0) along
  (0, cos 0.6, sin 0.6);
- the box x 0.8 to 1.4, y −0.05 to 0.3, z −0.4 to 0.4;
- `intersect` of the two. The face is a quarter wall, bounded by two rim
  rows and two fitted section curves.

## Where it is lost

`chord_polygon_area`, `crates/geom-brep/src/props/quad/trimmed.rs`. The flux
is finite (width 1.7e-6); the area alone is lost.

- One of the two fitted curves ends at v = −1.04e-17, where the wall's chart
  starts at 0.
- The columns of the area start at `v₀`, the lowest `v` of the polygon, so
  every column's first cell runs from −1.04e-17 to 0.
- That cell lies off the chart. Its hull (`AreaRule::cell`) is refused, with
  slopes of ∞, and its pad is NaN. The first of the 119 cells lost so is
  u (0.68533, 0.68792), v (−1.04e-17, 0).

The function's docs name this hazard for a chord read between its ends, and
clamp it there. The chord's own end is not clamped. The flux rule clamps its
ranges to the chart, so it reads the same polygon.

**The number that is off is the fitted image's end**, not its derivative and
not a span of no length. So either the image is held to the chart where it
is made, or the area reads a polygon a rounding past the chart as the flux
does. The two owners choose which.

## What else refuses so

With one wall an arc (that row's branch) the pose above measures. Another
does not, which main measures: tilt 0.3, the axis at 1.001, `subtract`, at
1e-6, with y −0.6 to 0.3 or −0.05 to 0.3. The words are the same; its cell
was not traced.

## Closed

Neither at the image nor in the area's columns, but where the trim polygon
is made, so that the flux and the area read one polygon
(`TrimCell::held_to`, `crates/geom-brep/src/props/quad/trimmed.rs`): a corner
that stands off any side of the chart by no more than its own bracket and a
few roundings is moved to the side, and the distance joins the corner's
slack, which both readings pay for. A corner further off stays, and is read
as before.

The pose above measures, 0.0030822760 ± 3.6e-8, and with the part out of the
box makes the whole. It needs its last bits: the second vertex at
`cos(45° + π)` and the first section placed by the identity. The pose at
tilt 0.3 measures on main with this and without it, to the digit. On
`lathe/loft-exact-wall`, where it refuses, it has not been read with this.
