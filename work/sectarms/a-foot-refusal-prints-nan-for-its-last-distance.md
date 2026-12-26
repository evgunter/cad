---
id: a-foot-refusal-prints-nan-for-its-last-distance
kind: issue
title: A foot point that would not converge is refused with a last distance of NaN metres
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by SECTARMS (2026-12-24) while driving cuts of a loft's waist.

## What

`ssi: the certified foot point at t = 0.5 would not converge (last distance
NaN m), so the on-locus residual against the NURBS operand cannot be stated`

The reader is told a number that is none. The pose is a square loft cut
upright through its waist, at x = 1.02 or 1.03, and at x = 1.045 a minted edge
refuses with `FootPointInconclusive { sample: 2, last_distance: NaN }`. That
those cuts refuse at all is
`work/sectarms/a-lofts-waist-cut-upright-refuses-a-foot-point-at-scattered-places.md`.

## Where the NaN comes from

`crates/geom-brep/src/ssi/certify.rs` builds `FootPointInconclusive` with
`last_distance: f64::NAN` where a projection run stopped with no best
iterate. `chart_foot` (`crates/geom-brep/src/edge_nurbs.rs`) does the same
where its inversion leaves a cell unsettled. A run that held an iterate
reports its distance (`crate::stopped_foot::best_distance`). Why the run at
t = 0.5 held none was not read.

## What closes it

The distance is an `Option`, or the two cases are their own variant, so that
the message says no distance was read, and no refusal of `geom-brep` prints a
NaN.
