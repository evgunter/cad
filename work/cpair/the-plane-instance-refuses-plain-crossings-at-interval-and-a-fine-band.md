---
id: the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band
kind: issue
title: At a band of 1e-12 the plane instance refuses joints, ends and crossings that the reader in space decides
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: cpair/plane-instance-fine-band
---

## What

At a band of 1e-12 (a run takes none under 1.37e-12, `.config/least-eps`),
`curve_pair::InOnePlane::on_record`
(`crates/geom-brep/src/curve_pair/plane.rs`) refuses some plain meetings
that `curve_pair::meet` decides: crossings, an end on the other's inside,
and the joint of two neighbours at their vertex.

**At `Interval`.** Sixty random pairs of each kind on each of two planes,
the flat one through the origin and a tilted one 1.3 km from it. Lines are
2 to 40 m long, circles 4 to 40 m in radius, and ellipses 8 to 40 m with
the lesser axis 0.2 to 0.9 of the greater; the arcs run over 0.3 to 3
radians. The two meet at a point that is drawn on both, at an angle whose
sine is 0.4 or more, which leaves 41 to 49 of the sixty. The pairs that the
instance refuses and `meet` answers, flat plane then tilted:

| pair | crossing | joint | an end on the other's inside |
|---|---|---|---|
| line × line | 1, 24 of 45 | 0, 0 | 0, 0 |
| line × circle | 24, 5 of 44 | 0, 0 | 0, 1 |
| line × ellipse | 28, 2 of 43 | 0, 0 | 0, 0 |
| circle × circle | 39, 12 of 48 | 3, 1 of 48 | 5, 28 of 49 |
| circle × ellipse | 6, 0 of 46 | 17, 5 of 44 | 15, 14 of 43 |
| ellipse × ellipse | 0, 0 of 41 | 11, 5 of 41 | 9, 0 of 45 |

They refuse on three rows:

- the pair's gap (`MeetRead::PairGap`): every crossing but two, and what is
  left of the circles on the flat plane;
- `EdgePairPose::CoplanarSubSide`, as a touch: the joints and the ends of a
  pair with an ellipse;
- `CarrierRead::Gap`: the ends of a circle on a circle, on the tilted plane.

For two ellipses the instance also answers up to 8 of 45 that `meet`
refuses. With spans of 4 m and less, and at bands of 1e-9 and 1e-6 at any of
these sizes, no pair was refused that `meet` answers. An earlier draw had one
at 1e-9: a line that crosses a circle of 0.22 m, with its origin 20 m away.

**At `f64`** a coordinate of 10 km rounds by about the band. Of 200 lines
that cross a circle of that radius, 32 refuse in at least one order where
`meet` answers, and 22 in both. At 1 km and less none does.

A refusal is loud, so nothing is answered wrongly.

## What is known of the cause

Reading the root by `Found::read`, as the arms in space do, does not
help, so the width comes from the charted carriers: `Chart::span` turns
an edge's directions and moves its origin, and each operation widens the
box by a rounding at the coordinates' size. The gap reads both carriers at
their parameters' boxes, and each box widens its point along the carrier.
Reading one carrier against the arm's own point refused up to 5 fewer of
each 60, but that point can be the same curve's, and then the gap reads
nothing. Standing the chart at a point (`stood`) took the box of the origin
itself out of both spans, and is not enough here. A chart that takes fewer
operations does help: with the seam rolled into the plane and not turned
back from a tangent, the joints of two ellipses on the flat plane went from
24 of 41 to 11.

## Whom it stops

Check 9 and the census, which chart every edge, when they move onto the
instance; both wait on this row. Every two neighbours of a loop are a joint,
so one refused joint refuses the loop.

Profile validation it does not stop. A sketch charts nothing
(`InOnePlane::in_sketch`), and on the same carriers its segments refuse no
more than `meet` does up to 20 m. At 100 m both refuse nearly all.

## What would close it

A chart that widens less, and a gap read at one member of each parameter's
box. The second would not cure the joints with an ellipse, which refuse on
the side of a root and not on the gap. Or a measured statement that no body
is validated at `Interval` with a band this fine.
