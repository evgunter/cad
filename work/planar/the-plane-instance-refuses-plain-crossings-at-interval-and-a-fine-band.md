---
id: the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band
kind: issue
title: At Interval and a band of 1e-12 the plane instance refuses plain crossings that the reader in space decides
status: open
opened: 2026-12-24
priority: P2
---

## What

At `Interval` and a band of 1e-12, `curve_pair::InOnePlane::on_record`
(`crates/geom-brep/src/curve_pair/plane.rs`) refuses some plain crossings
that `curve_pair::meet` decides. A review drew 60 random pairs of each
kind on each plane, with spans up to 20 m and line origins up to 30 m from
the crossing. The pairs that the instance refuses and `meet` answers:

| pair at `Interval`, band 1e-12 | crossing, flat plane | crossing, tilted | touch, flat | touch, tilted |
|---|---|---|---|---|
| line × line | 11 | 34 | | |
| line × circle | 19 | 25 | 5 | 12 |
| line × ellipse | 19 | 23 | 6 | 6 |
| circle × circle | 26 | 28 | 21 | 22 |
| circle × ellipse | 9 | 0 | 5 | 0 |
| ellipse × ellipse | 1 | 0 | 7 | 0 |

These are of `h3_against_meet`, in `crates/geom-brep/tests/h3_probe.rs`
of commit b3a9ac96ca, with `H3_N=60`. The crossings there come at any
angle. At a wide angle alone the review counted 7 and 20 for two lines, 3
and 10 for a line and a circle, and 4 and 5 for a line and an ellipse, on
an earlier head. Where one curve is an ellipse and the other a circle or an
ellipse, the tilted plane goes the other way: the instance answers 19 to 29
of 60 that `meet` refuses.

The refusals printed are on the pair's gap (`MeetRead::PairGap`), with
enclosures like `[0, 1.7e-12]`. There were none at `f64`, nor at
`Interval` with a band of 1e-6. At 1e-9 there was one: a line that crosses
a circle of 0.22 m, with its origin 20 m away. A refusal is loud, so
nothing is answered wrongly.

## What is known of the cause

Reading the root by `Found::read`, as the arms in space do, does not
help, so the width comes from the charted carriers: `Chart::span` turns
an edge's directions and moves its origin, and each operation widens the
box by a rounding at the coordinates' size. The gap reads both carriers at
their parameters' boxes, and each box widens its point along the carrier.
Reading one carrier against the arm's own point refused up to 5 fewer of
each 60, but that point can be the same curve's, and then the gap reads
nothing. Standing the chart at a point (`stood`) took the box of the origin
itself out of both spans, and is not enough here.

## Whom it stops

No one yet: nothing reads the instance. A profile's validation charts
nothing (`InOnePlane::in_sketch`), so this is about edges: check 9 and the
census, when they move onto it.

## What would close it

A chart that widens less, a gap read at one member of each parameter's box,
or a measured statement that no body is validated at `Interval` with a band
this fine.
