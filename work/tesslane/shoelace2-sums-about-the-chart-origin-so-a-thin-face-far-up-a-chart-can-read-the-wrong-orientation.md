---
id: shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation
kind: issue
title: planar::shoelace2 sums about the chart origin, so a thin trim polygon at a large chart coordinate can get its area's sign from rounding and refuse TrimLoopOrientation on a valid face
status: closed
opened: 2026-11-14
priority: P3
cost: E
closed: 2026-12-14
pr: 8777
---


## Finding

Found by the review of TESSLANE's winding-rule unit (`tesslane/winding-rule`),
2026-11-14. Latent, and older than that unit.

`mesh::planar::shoelace2` sums `p.u·q.v − q.u·p.v` over the polygon's sides as
the coordinates stand, that is about the chart's origin. Over the reals the sum
does not depend on the anchor. In floats each term is of size `|u|·|v|` while
the sum is the polygon's area, so a thin polygon far from the origin loses its
area to cancellation: a sliver of a tall cylinder's wall at chart `v` near `H`
has terms near `u·H` and an area near `Δu·Δv`, and once `Δu·Δv` falls under an
ulp of `u·H` the sum's SIGN is rounding.

`trimmed::trim_orientation` reads `PolygonOrientation::of_signed_area` off that
sum and, on the cylinder and sphere arms, compares it with the face's sense. A
sign from rounding there refuses `TrimLoopOrientation` on a valid face, or
`MissingEntity { "degenerate trimmed boundary" }` if the sum lands on zero. The
emit passes (`planar`, `curved`, `trimmed`) read the same sign to wind their
triangles, where a wrong one flips a whole patch.

`walk::loop_area` anchors its fold at the loop's own bbox centre for exactly
this reason, and its docs carry the argument.

## What would witness it

A cylinder wall trimmed to a sliver (`Δu·Δv` a few ulps of `u·v`) with its `v`
range placed far along the axis from the surface's `origin`, meshed through
`tessellate`: the face is valid and refuses `TrimLoopOrientation`. A unit row
on `shoelace2` with a thin rectangle translated to large `v` shows the sign
without a body.

## What closing it takes

Sum about a polygon-local anchor (the first point, or the bbox centre as
`loop_area` does). That moves what the planar lane computes, so its digests are
re-derived with the cause named.

2026-11-20 (`tesslie/empty-patch`, PR 7196): a sum landing on zero no longer refuses `MissingEntity` in `trim_orientation`. The face goes on to the constraint pass, which refuses `BoundaryBoundsNoRegion` where the loops bound nothing and `TrimLoopOrientation` where they bound a region but have no orientation. The sign question this row raises is unchanged.

2026-12-07 — (TESSLANE unit 6, PR 8613) `walk::loop_area`, the precedent this row cites, retired with the curved lane (the file is now the crate-private `boundary` module, which holds no area). The defect, `planar::shoelace2` summing about the chart origin, is unchanged.

## Closed (2026-12-14, PR 8777)

`planar::shoelace2` is gone from `src`. Every orientation read in `mesh` goes through `geom_brep::PolygonOrientation::of_polygon`, which takes the sign of the polygon's area in exact arithmetic (`geom_core::exact::Expansion`), so no anchor is involved and a thin loop far from the chart's origin reads its true sign. This is not the fix "What closing it takes" describes: a float sum about a polygon-local anchor was tried first on this PR, and the review showed that it loses the exact zero of a loop that retraces itself (370 of 380 retraced rings read a sign). No digest moved.

The implementer measured the defect on the planar lane before fixing it: 58 of 200 valid plates (a round hole of radius 3e-6 down to 3e-8 near a far corner of the plate [-700, 700]²) refuse `TrimLoopOrientation` when an up-front ring read is put on the old sum. Four of them are rows (`a_ring_outside_its_face_refuses::small_holes_far_from_the_planar_charts_origin_mesh`). No body through the public doors witnesses the chart lane's half (the cylinder sliver above); the function's own rows cover it.

What is left is a different thing and has its own file: where a planar face is thinner than its coordinates' own spacing, the projection onto the chart can round its polygon to no area or to the other winding, whatever reads the sign afterwards (`a-planar-face-thinner-than-its-coordinates-spacing-is-wound-by-rounding`). Float area signs outside `mesh` have their own rows: `the-trimmed-quadrature-takes-its-sign-from-a-float-shoelace-about-the-chart-origin`, `step-import-reads-area-signs-raw-outside-decide` and `uvdump-checks-a-loops-winding-by-a-float-shoelace-about-the-chart-origin`.
