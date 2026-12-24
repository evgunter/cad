---
id: a-foot-refusal-prints-nan-for-its-last-distance
kind: issue
title: A loft cut 0.03 into its waist refuses a foot point that would not converge, its last distance NaN metres
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by SECTARMS (2026-12-24) while driving cuts of a loft's waist.

## What

A square loft of half-widths 1.4, 1, 1.4 at z = 0, 1, 2 (v-degree 2), in
common with a box whose face is `x = 1.03`, at ε 1e-6, refuses
`GermSectionUnbuilt`, wall against plane:

`ssi: the certified foot point at t = 0.5 would not converge (last distance
NaN m), so the on-locus residual against the NURBS operand cannot be stated`

Two things are wrong with it:

- the reader is told a number that is none;
- the cut is an ordinary one. With the face at 1.003, 1.01 and 1.1 it
  builds, and at ε 1e-9 it was read at 1.001 and nearer, where it builds
  from 1.000003 on.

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
NaN. The cut at 1.03 builds, or its refusal says what stopped the projection.
