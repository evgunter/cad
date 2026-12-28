---
id: a-pocket-in-a-spline-wall-parted-on-its-own-seam-refuses
kind: issue
title: A solid whose closed spline wall is parted on its chart's seam refuses every operation that keeps both faces
status: open
opened: 2026-12-26
priority: P1
cost: M
---

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.0,
0.7), t)`: one closed spline wall held as two faces, and one of the two
generators that part them is the line where the wall's chart ends and begins
again. A pocket in its side refuses at `subtract` and `union` as every wall of
this kind did before
`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`:
`LeverArm(Seam)`, margin `Invalid`. The edge alone is held by
`a_generator_on_the_charts_seam_refuses`
(`crates/topo/src/boolean/one_record_seam_rows.rs`).

## Cause

`geom_brep::one_smooth_line` takes a line of the chart only off both ends of
its domain. At a closed chart's seam the wall has a normal on each side, and
the bound on the wall's bend reads one side of it at a time. Since PR 11012 `chart_normal_at`
compares them at one point, and no reader compares them along the line. Points
do not answer it: the row's second wall is smooth at every station of the
must-carry rule and turns by 0.5 rad over a stretch between two of them.

## What cures it

A bound on the turn between the two sides' normals over the whole line, from
the net. The derivative across the seam is, on each side, a spline along the
line whose control vectors are the differences of the last two columns of
control, or of the first two. Where one side's are the other's times one
positive number, within a bound that the band decides zero over the faces'
reach, the wall is smooth along the whole seam. The wall's weights and the
derivative along the line enter the bound for a rational net.

The bend at each side is read by `NurbsLane::bend_radius_beside` with
`LineSides::Above` at the domain's low end and `LineSides::Below` at its high
one.

Done when the solid above builds its pocket in every operation, and the wall
with the corner between two stations still refuses.
