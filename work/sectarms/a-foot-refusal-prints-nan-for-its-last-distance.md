---
id: a-foot-refusal-prints-nan-for-its-last-distance
kind: issue
title: An inconclusive foot point reports its last distance as NaN metres
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by SECTARMS (2026-12-24) on a cut beside a loft's waist.

## What

A square loft of half-widths 1.4, 1, 1.4 at z = 0, 1, 2 (v-degree 2), against
a box whose face is `x = 1 + 30 ε`, refuses `GermSectionUnbuilt`, and its
message ends "last distance NaN m". The reader is told a number that is
none, for a refusal whose recourse depends on how far the foot stood.

## Where it comes from

Two places build `FootPointInconclusive` with `last_distance: f64::NAN`:

- `chart_foot` (`crates/geom-brep/src/edge_nurbs.rs`), where the inversion
  leaves a cell unsettled or is refused, so no iterate was held;
- the section's limb (`crates/geom-brep/src/ssi/certify.rs`), where a
  projection run stopped with no best iterate.

By reading, the pose above comes through the first. A run that held an
iterate reports its distance (`crate::stopped_foot::best_distance`).

## What closes it

The distance is an `Option`, or the two cases are their own variant, so that
the message says no distance was read. A row holds both messages, and no
refusal of `geom-brep` prints a NaN.
