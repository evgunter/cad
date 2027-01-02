---
id: an-interval-cylinder-reads-its-anchors-offset-at-the-axis-origins-distance
kind: issue
title: An interval cylinder face reads its anchor's offset from the axis through the plain foot, at the axis origin's distance
status: closed
opened: 2026-12-18
priority: P2
cost: M
closed: 2026-12-24
---


Filed by the cylinder-shape lane (PR 9570) on review: the exact
`axis_foot` path is unreachable from a cylinder face at `Interval`.

## What

`cylinder_shape` (`crates/geom-brep/src/props/curved.rs:1788`) reads
the anchor's offset from the axis through `Real::axis_foot`, passing
the anchor's lever and offset. At `Interval` the method takes its
exact path only where every input is a stated point within `2^±100`
(`crates/geom-core/src/interval.rs:876`), and the face anchor is never
one: its lever is a min over carrier evaluations and its offset a mean
of differences from it, each an enclosure of non-zero width. So every
interval cylinder face reads `d` through `plain_axis_foot`, whose
width carries the axis origin's distance from the anchor: the
`[geom-brep.face-anchored.shape]` clause, that the axis origin is no
lever, holds at `f64` (and `Sym`) but not for an enclosure's width.

Measured against 60-digit mpmath references
(`scripts/oracles/cylinder_strip_mpmath.py` since 2027-01-02, over
`a_cylinder_face_reads_no_datum_at_a_lever.rs`'s records, all
contained):

- a 1 km seamless band a micrometre high, turned and moved 600 m:
  interval flux `7.2e-3` of its area wide (`6.5e-6` for the area);
  at home `2e-12`;
- the needle drum's wall (`r = 10.5e-12`, centres at the origin):
  interval flux `1.65e-7` of its area wide, wider than the flux
  itself (`1.05e-11` of the area).

**A cone face has the same limit** (`props/cone_shape.rs`, through
`Real::cone_foot`): at `Interval` its anchor's standing off the cone is
the plain enclosure, as wide as the apex's distance rounds. A metre wall
turned and moved 600 m reads its flux `1.3e-11` of its area wide with its
apex 1 km off, `5.5e-10` at 100 km and `1.1e-9` at 200 km; at home, where
the enclosures are narrow, `1.2e-14` at each
(`scripts/oracles/cone_face_mpmath.py`). The same cure reaches it.

## Cure

Read `d` from stated points: snap the anchor to the stated point its
`f64` structure gives (the mid of each coordinate) before the foot,
and carry the snap's displacement `δ` as `δ·A⃗` in the position term,
exact since `S(a + δ) = S(a) − δ·A⃗`. That
needs a `Real` method to take a point's mid at `Interval` (identity
elsewhere), which is a trait change, so it is its own unit. Measure
the two records above before and after; the width rows in
`the_interval_lane_encloses_every_strip` and
`a_seamless_band_reads_its_flux_to_its_records_digits` guard them now.

## Closed, and its two widths are not this (NEARPOINT, `nearpoint/cylinder-axis`, 2026-12-24)

`Real::axis_foot` at `Interval` now reads the exact foot at its inputs'
middles and adds each input's width once, so the offset is as wide as
the anchor itself, plus half an ulp of the axis's direction times the
axis origin's distance. The snap that the cure above asks for is not
needed.

The two records' widths did not move, so the offset was not their cause:

- the 1 km band's offset read `7.5e-12` wide and reads `4.5e-12`; its
  flux is still `7.2e-3` of its area wide, and `5.8e-3` read about its
  own vertex. Its rims are a kilometre across and a micrometre apart,
  so their own rounding is what is left;
- the needle's offset read `8.7e-16` to `1.6e-15` wide and reads
  `1.6e-16` to `3.3e-16`; its flux is still `1.65e-7` of its area wide.
  Its rims' points round at their coordinates, up to a metre, against a
  radius of `1e-11`.
