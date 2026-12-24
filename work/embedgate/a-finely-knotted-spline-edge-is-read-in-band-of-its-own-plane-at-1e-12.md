---
id: a-finely-knotted-spline-edge-is-read-in-band-of-its-own-plane-at-1e-12
kind: issue
title: At ε 1e-12 a fitted section of some 1,800 control points, all within 4e-15 m of its plane, is read in band of it, so the plane has no image of its own edge
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: M
---

**Closed 2026-12-24 by PR 10603.** On a plane the incidence test also reads the
control points the span rests on, and takes the smaller distance. Both pairs hold
at 1.37e-12, the least ε since main raised it, in both poses, and the row
`a_plane_cutting_a_wall_to_its_end_holds_with_it` asks them there.

## Finding

Traced on the wavy loft united with a block
(`crates/sweep/tests/a_plane_across_a_spline_wall_is_read_along_their_edge.rs`),
its two walls along `x` against the plane that cuts them, at ε 1e-12, then a run's strict ε (the
least is 1.37e-12 since, `.config/least-eps`, which the readings below are
wide of too).
Both pairs refuse on the budget there, in both poses, and hold at 1e-9 and
1e-6.

- About nine in ten of the 4,096 pairs of cells lie along the middle of the
  cut, with no vertex near, as built (Edge 35v1 and 34v1). The wall is read in
  each. The plane is `Structural` at the edge: it has no image of it
  (`topo::injective`'s `plane_curve`).
- The door that derives the image refuses first: `chart_pcurve_over` ends
  `Incidence(Undecided)` at `ChartIncidence::Spline`
  (`crates/geom-brep/src/pcurve_cache.rs`, `net_sampled_incidence`).
- The section is fitted finer at a smaller ε: 262 control points at 1e-9 and
  1,818 at 1e-12. Every one is within 4e-15 m of the plane, and so are the
  curve's two ends. The test encloses the greatest distance at its 64 samples
  as `[0, 4.7e-12]` to `[0, 1.2e-11]`, which decides nothing at 1e-12.

So the curve is on the plane, and the reading of it is too wide. The reason
is read off the code and not measured: a sample's parameter is an enclosure
some 1e-16 wide, which is a large share of a span this short, and the
curve's point is evaluated in space before its distance is taken. There the
width multiplies coordinates of a metre, and not the 1e-15 that they differ
from the plane by.

## A way to read it tighter

On a plane the distance is affine in the point, so the curve's distance is the
curve of its control points' distances, with the same knots and weights.
Evaluated so, a parameter's width multiplies numbers of 1e-15. It is the same
quantity at the same samples and the same band.
