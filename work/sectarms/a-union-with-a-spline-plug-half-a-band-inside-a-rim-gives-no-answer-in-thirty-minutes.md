---
id: a-union-with-a-spline-plug-half-a-band-inside-a-rim-gives-no-answer-in-thirty-minutes
kind: issue
title: A union with a spline plug whose foot sits half a band inside a rim gives no answer in 30 minutes
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## What

`topo::union` of a solid with a spline plug whose foot is a circle half a
band inside the solid's rim ran for 30 minutes without an answer at ε 1e-9,
and at 1e-12 it refuses after 17 to 24. The plug whose foot is half a band
*outside* the rim builds, right, in 3 to 11.

## Recipe

Both partners have a flat cap of radius `R = 0.5` at `z = 1`:

- the cylinder: a circle of radius `R` about the origin, extruded from
  `z = 0` to `1`;
- the half ball: a ball of radius `R` about `(0, 0, 1)`, poled along `z`,
  cut by the slab `0 ≤ z ≤ 1`.

The plug is `sweep::loft_body`, degree 2 in `v`, over three circles (two
half-turn arcs each) at `z = 1`, `1.2`, `1.4`, of radius
`R + t·ε + 0.5·(z − 1)²`. Its wall leaves the cap's plane at a right angle,
so it goes on at a tangent from the cylinder's wall. `t = −0.5` is the slow
pose, `t = +0.5` the one that builds.

## Times

Release builds, one run each, on a box shared with other runs, so good to
about a factor of two. Main is `1838512f8d`.

| partner | ε | `t` | main |
|---|---|---|---|
| cylinder | 1e-9 | −0.5 | no answer at 1800 s |
| half ball | 1e-9 | −0.5 | no answer at 1800 s |
| cylinder | 1e-12 | −0.5 | refused, 1448 s with the intersection |
| half ball | 1e-12 | −0.5 | refused, 1273 s with the intersection |
| cylinder | 1e-9 | +0.5 | builds, 659 s with the intersection |
| half ball | 1e-9 | +0.5 | builds, 504 s with the intersection |

The intersection is empty in every pose that ended. The refusal is
`EdgeUndescribed { edge: EdgeKey(11v3), failure: Intersection, cause:
DescriptionUncertified { error: PlaneNurbs(TubeNotOneArc { rungs: 20, .. })
} }`, on the half ball `EdgeKey(6v3)`.

## Where the time goes

Stack samples of the cylinder's pose at 1e-9, on
`sectarms/guard-asks-the-faces-first`. At 1 and 2.5 minutes the run is in
the sections' boundary pass (`geom_brep::ssi::boundary::strip_reach`, under
`topo::boolean::vtxfac::apex_line_pair`). At 4.5, 5 and 12 minutes it is in the
description of the result's edges, where no answer comes:
`topo::boolean::ops::describe_minted_edges` →
`geom_brep::edge_nurbs::residual_nurbs_limbs` → `ssi::certify::limb_three` →
`probe_tube_chart` → `ssi::one_arc::one_arc` → `boundary_zeros`. The edge
is the foot's circle, of the cap's plane and the plug's wall, and it lies
along the wall's own chart side.

## Kin

- `a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes`
  (SSIEDGE): the same description, of a plane and a tube's spline wall, slow
  in the chart-domain limb and refused as `TubeStraddles`.
- `a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary` (SPLICE):
  the same proof, along a chart side.

## Owed

A refusal in seconds where the one-arc proof cannot succeed along a chart
side at any rung, or the proof.
