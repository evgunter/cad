---
id: a-conic-against-a-wall-or-a-sphere-is-decided-by-a-squared-form-over-twice-the-radius
kind: issue
title: A conic against a plane, a wall or a sphere is decided by a squared form over twice the radius, so a large rim beside a thin parallel wall is refused
status: dispatched
opened: 2026-12-27
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/conic-distance-pose
---


Unit U2 of `site-rounding-charges-owed-a-re-posing`.

## The second treatment

A conic's walk against a torus, a sphere or a wall reads its distance from the
surface, in metres and at the point (`crate::conic_distance`). The pose in
front of it, `curve_face::pose`, still decides from `|p|² − r²` over `2r`,
expanded in the conic's angle. That form rounds at the square of the conic's
reach over the surface's radius, so it carries a noise bound, and
`EdgeFacePose::Noise` refuses wherever the bound passes the band, before any
extreme is read.

## What goes wrong

`curve_face::cross` on `dbec2bbc876`, a circle square to a wall's axis. Each of
these is refused on `EdgeFacePose::Noise`:

| ε | circle's radius | wall's radius | where the wall stands |
|---|---|---|---|
| 1e-9 | 10 m | 0.1 mm | by the centre, clear of the rim by metres |
| 1e-9 | 100 m | 1 cm | by the centre, and also on the rim |
| 2e-12 | 1 m | 1 mm | on the rim |
| 2e-12 | 10 m | 1 mm | by the centre |

At 1e-9 that takes a large rim beside a tiny wall. Whether an operation meets
it was not asked. The band is P1 for the second treatment, not for the harm.

A wall whose origin is stored far off is refused for the same reason, on
`the-curve-face-poses-noise-meter-refuses-a-circle-on-a-cylinder-stored-far`
(GERM); `slit`'s `off_by_a_point` covers for it there, and goes with this unit.

## The sites (35)

- `geom::curves::conic::polynomial`, 24: `Position::{height,
  squared_distance, exact}`, the compensated constant, `noise`,
  `split_second`, `extremes_at`, `offset_crests_rounded`.
- `geom_brep::implicit`, 6: `quadric_form`, and `circle_sphere_harmonic` (5),
  which is already a factored distance.
- `curve_face::circle_roots`' `FirstHarmonic::noise`.
- `curve_face::pose`, 4: `lane_first_as`, whose bound is the second harmonic's
  amplitude and no rounding, and three `Rounded::exact` into `Graze.form`,
  which charge nothing (`a-graze-carries-its-form-and-noise-as-two-fields`).

Some of `polynomial`'s stay until U5 and U6 of the parent no longer read them.

## What removes them

The extremes read as distances from the wall's axis, or the sphere's centre,
less the radius, about a point of the axis beside the conic.
