---
id: a-spline-faces-smooth-edge-walk-carries-no-drift-bound
kind: issue
title: Check 4's walk between stations carries no drift bound beside a spline face, so a spline-beside cusp or seam never reads its bend determined
status: open
opened: 2026-12-14
priority: P3
cost: M
---


## What

Check 4 reads a spline face's wedge off its chart's jet at each
station (`tier-3-reads-a-spline-faces-wedge-from-its-jet`), but the walk
between stations has no drift bound for it: `geom_brep::tangent_span_bounds`
(`crates/geom-brep/src/tangent.rs`) has no closed second-fundamental-form
bound for a `Nurbs` or `Approx` surface, so `WedgeWalk::walk_span`
(`crates/geom-brep/src/edge_wedge.rs`) hands the second-order walk
`WalkSpan::undrifted()` whenever a face is a spline. The walk then reads
its ends at the stations alone and never certifies the bend between them.

Effect: a spline-beside cusp classes `End { bend: UnderDetermined }` and
a spline-beside seam `Seam { bend: UnderDetermined }`, marked
`SmoothUnderdetermined`, where the same edge between analytic faces
reads `Tangent`. Witness: `a_cusp_loft_reads_its_nurbs_seam_a_cusp`
(`crates/sweep/tests/a_swept_cusp_is_legal_at_rest.rs`). The class and
legality are right; only the bend's determination is lost.

## Owed

A drift bound for a chart's normal curvature over a span of its image
(a certified curvature bound on the chart over the pcurve's box, as
`NurbsLane::chart_arm` already bounds the chart's length scale), so the
walk covers a spline face as it covers an analytic one.
