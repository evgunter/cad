---
id: a-spline-walls-arm-is-poison-where-a-crease-runs-anywhere-on-its-net
kind: issue
title: a spline wall's arm is invalid wherever its net holds a crease run, however far from the point read
status: open
opened: 2026-12-24
priority: P4
cost: M
---


(Reviewer's finding on PR 10296.)

## Witness

A flat wall of degree 2 on the knots `[0, 0, 0, .3, .3, 1, 1, 1]`, square to a plane, with a vertex splitting their shared line at `0.5`. The join refuses `JoinUndecided`, `Regularity` with an invalid margin, at every ε, though the wall is smooth at the vertex. A run on the other side of it (`.7`) does the same. `a_wall_creased_away_from_the_vertex_refuses_and_finishes_no_body` (`crates/topo/src/boolean/edge_join.rs:4307`) pins both.

## Cause

`seam_face_reading` (`crates/geom-brep/src/dihedral.rs:1275`) bounds the wall's arm over its whole net (`chart_curvature_arm`), and the bound refuses a net with an interior crease run: an integral net wherever the run lies, a rational one where it is within the reach. The refusal is a poison arm. Every reader of a seam beside a spline face has it, the describers of the Boolean and the split included.

## Reach

No finished body holds such a wall, so no Boolean operand does: check 1 refuses a face chart with an interior crease wherever it runs (`surface_crease_errors`, `crates/topo/src/validate.rs:8803`). The loft cuts its walls at their creases, one per slab at degree 1 through three sections, and the import gives each face its side's sub-net. What reaches it is a body under construction whose chart the caller put there, and the answer is a typed refusal.

## Fix

Bound the arm over the crease-free patch that holds the point's own parameters. Between two runs of multiplicity the degree the sub-net is an exact slice of the control points and weights, as `split_net_u` in `crates/step-import/src/knot_split.rs` takes it.

## Read 2026-12-26 (nothing run)

Whether the point's parameters are at hand: yes. `seam_face_reading`
(`crates/geom-brep/src/dihedral.rs`) has `uv`, already named in the chart's
domain, and drops it when it calls `chart_arm_or_poison(lane, chart, p, ..)`.
The arm's doors (`chart_curvature_arm`, `NurbsLaneOf::chart_arm`) take the
point in space only, so the fix changes that trait method or slices the net
before the call.
The crease lines are known there too: `ChartArmCells`
(`crates/geom-brep/src/offset_meters.rs`) keeps `crease_u` and `crease_v`
beside its cells. `split_net_u` is a private `f64` function of `step-import`,
which `geom-brep` cannot call, so the slice would need a home lower down.
