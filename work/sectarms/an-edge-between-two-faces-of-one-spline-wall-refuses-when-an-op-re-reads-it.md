---
id: an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it
kind: issue
title: A solid with a closed spline wall refuses every subtract and union that keeps both of the wall's faces
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P0
cost: M
---

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.2,
0.7), t)`: one closed spline wall, held as two faces that meet along the
generators at 0.2 and 0.7. A pocket in its side (a brick, x 0.7 to 3, y 0.02
to 0.3, z 0.3 to 0.7, as it stands or turned 45° about the axis) and a rod of
radius 0.2 through the wall refuse alike at `subtract` and `union`:
`Escalated { decision: LeverArm(Seam), margin: Invalid }`, predicate
`WedgeRead::Arm`. `intersect` builds. The bulging `barrel(1.0, 0.0)` does the
same. Seen on main f5fdd8adbf at ε 1e-9 and 1e-6; at 1.37e-12 the straight
barrel's pocket too, and the rod and the bulging wall gave no answer in 90 s.

## Cause

The refused edge is the wall's own generator at 0.2, well away from the tool.

- `subtract` and `union` keep both faces of the wall. The merge can't glue
  them, since the glued face would close round the wall's period, and records
  a skip (`PeriodClosure`). `describe_worklist` (`boolean/ops.rs`) then lists
  every boundary edge of a skipped face, and `describe_edges` re-reads each.
- The generator reads `Smooth`, rightly, and its stored chart description is
  not stale. The `Smooth` arm still asks `must_carry_reading`, which reads
  both faces by their implicit forms (`geom_brep::must_carry_over_edge`). A
  spline has none, so its lever arm is no number and the margin is `Invalid`.
- `intersect` keeps only the piece of wall under the tool, on one face, so
  neither generator is in its result and nothing is skipped for the wall.

A closed cylinder's two faces take the same path and pass, having an implicit
form. A round loft of `sweep::loft_body` is one spline per arc, so its walls
are never two faces of one record and it builds.

## Why the edge is there

The wall's two faces meet along both generators, at 0.2 and at 0.7. The merge
absorbs one face into the other by killing one of the two, and the edge left
would then have the merged face on both its sides: the face would go right
round the wall and close on itself. A closed wall is no simply connected
carrier, so `closes_its_period` (`merge_faces.rs`) foretells that and records
the run as `PeriodClosure`, before any write. A closed cylinder's two halves
are left the same way. So the generators are two edges where one would do, and
the pair is described again at every operation that keeps both faces. This row
does not change the merge.

## Built

`describe_edges` takes an edge inside one surface record as resting in that
surface's chart, with no second order asked (`inside_one_record`,
`boolean/ops.rs`). The key is the ground: two records of one shape still owe
what they owed. For a surface with an implicit form it is enough. For a spline
both sides must also state one line of the chart, off its seam and off every
knot line of full multiplicity, with one sense
(`geom_brep::one_smooth_line`). That is read off the knots, so it holds along
the whole edge, and no station is read.

What is not shown so refuses as it did. The chart's own seam is
`a-pocket-in-a-spline-wall-parted-on-its-own-seam-refuses`, and an edge that is
no line of the chart is
`an-edge-inside-one-spline-wall-on-a-general-image-refuses`.

## A torus's two halves

The union of a torus's two halves stopped at the same arm. A torus about `y`
(R 2, r 1) is cut by a brick from `x = 1.7`, and `torus − brick` is united with
`torus ∩ brick`. An edge between two faces of the torus's one record, on a
fitted spline, refused `SeamUnspanned` (`WedgeChartRead::Span`) at 1e-9 and
1e-6. The rule is by key for every kind of surface, so it answers there too.

Measured with PR 10706, which the pose needs to come this far, in a scratch
copy: the union builds in both operand orders at 1e-9 and 1e-6, and at 1e-9
with the cut at 1.2, 2 and 2.6 and for r 0.5 cut at 2, each volume within its
pad of `2π²Rr²`. Cut at 1.5, and r 0.5 at 1.875, it stops earlier
(`RegionRayExhausted`), and at 1.37e-12 at the sector side. The torus's rows
come after that PR.
