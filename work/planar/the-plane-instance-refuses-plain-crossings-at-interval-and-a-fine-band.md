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
kind on each plane, crossing at a wide angle, with spans up to 20 m and
line origins up to 30 m from the crossing. The pairs that the instance
refused and `meet` answered:

| pair at `Interval`, band 1e-12 | flat plane | tilted plane |
|---|---|---|
| line × line | 7 | 20 |
| line × circle | 3 | 10 |
| line × ellipse | 4 | 5 |

The refusals printed are on the pair's gap (`MeetRead::PairGap`), with
enclosures like `[0, 1.7e-12]`. There were none at `f64`, and none at
`Interval` with a band of 1e-6 or 1e-9. A refusal is loud, so nothing is
answered wrongly.

## What is known of the cause

Reading the root by `Found::read`, as the arms in space do, does not
help, so the width comes from the charted carriers: `Chart::span` turns
an edge's directions and moves its origin, and each operation widens the
box by a rounding at the coordinates' size. Standing the chart at a point
(`stood`) took the box of the origin itself out of both spans, and is not
enough here.

## Whom it stops

No one yet: nothing reads the instance. A profile's validation charts
nothing (`InOnePlane::in_sketch`), so this is about edges: check 9 and the
census, when they move onto it.

## What would close it

A chart that widens less, or a measured statement that no body is
validated at `Interval` with a band this fine.
