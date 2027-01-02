---
id: a-conic-against-a-wall-or-a-sphere-is-decided-by-a-squared-form-over-twice-the-radius
kind: issue
title: A conic against a plane, a wall or a sphere is decided by a squared form over twice the radius, so a large rim beside a thin parallel wall is refused
status: closed
opened: 2026-12-27
closed: 2027-01-02
branch: oneround/conic-distance-pose
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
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

## Done

Against a sphere or a round wall a conic is read by its distance alone
(`curve_face::conic_quadric`'s module docs, "Against a sphere or a round wall").
The pose reads it clear of the surface round its whole turn, or lying on it over
the span, and the walk answers the rest. A stretch that the walk refuses is
settled at the distance's one turning point (`conic_distance::turned`). The
squared form, its noise bound and the first-harmonic arm are left to a cone.

The bound on the whole turn rests on the mean of the squared distance round it
and the amplitudes of its two harmonics (`conic_distance`, "Round the whole
turn"). It is loosest beside a surface far smaller than the conic, where it gives
up to twice the true spread.

**5 of the 35 sites close here**, `implicit::circle_sphere_harmonic`. The 24 of
`polynomial`, `quadric_form`, `FirstHarmonic::noise` and the pose's 4 are read
by a cone, a plane or a spline's row, and wait on U3, U5 and U6.

**The search of the span's own distance takes 256 pieces** (`RUN_BUDGET`), where
it took 64. On 48,000 arcs of conics that graze a wall to within a few bands, half
at 1e-9 and half at the least ε, the old reading refused 111 and 185 by that
budget. With 64 pieces the new one refused 94 and 154 so, and lost four answers;
with 256 it refuses 86 and 153, and loses one.

**The answer that is lost**, a "no meeting" at 1e-9: a circle square to a wall of
0.141 m, 15 ε wider than it and set 5 ε off its axis, over a span that starts where
it is nearest. It is 10 ε off the wall there, the band's edge itself, and which side
of it a rounding puts that is no reading. An earlier draw at 1e-9 and 1e-6 lost ten
more "no meeting"s, of circles set 1 ε and 5 ε off the axis. Six of them were
printed, and each stands 10.0 ε off where its span starts. Gained in the 48,000: 3,874
refusals that are answers now and 282 that lie on the wall. The oracle found none
of the new answers wrong.
