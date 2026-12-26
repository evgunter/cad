---
id: a-pocket-in-a-spline-wall-parted-on-its-own-seam-refuses
kind: issue
title: A solid whose closed spline wall is parted on its chart's seam refuses every operation that keeps both faces
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
---

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.0,
0.7), t)`: one closed spline wall held as two faces, and one of the two
generators that part them is the line where the wall's chart ends and begins
again. A pocket in its side refuses at `subtract` and `union` as every wall of
this kind did before
`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`:
`LeverArm(Seam)`, margin `Invalid`.

## Cause

`geom_brep::one_smooth_line` took a line of the chart only off both ends of
its domain. At a closed chart's seam the wall has a normal on each side, and
the bound on the normal's turn reads one side of it only. Since PR 11012 `chart_normal_at`
compares them at one point, and no reader compared them along the line. Points
do not answer it: the second wall of the row for the edge alone is smooth at every station of the
must-carry rule and turns by 0.5 rad over a stretch between two of them.

## Built

`one_smooth_line` reads a line that is an end of the chart as its seam
(`smooth_across_seam`, `crates/geom-brep/src/dihedral_side.rs`). The edge lies
inside the wall where all of this holds:

1. Both faces store it on an end of the chart, either end, by the same numbers.
2. The normal's turn is bounded on the cells at each of the two ends, so it is
   continuous on each side of the seam, and no crease line meets it.
3. The chart's two ends touch along the whole edge, over the faces' reach,
   read as two faces that share it as a row of their charts (`contact_over`).
   Each end is certified to hold the edge first, which is what closes the
   chart there.
4. The two sides' normals point one way at the edge's middle
   (`chart_normal_at`), since a wall folded back on itself touches as a smooth
   one does.

The reader of step 3 already bounds the sine between two normals along a line
from the net, so the bound that this row first asked for was not written anew.
It is asked once in a Boolean that keeps the seam edge between the wall's two
faces, and not at all in one that does not.

Two faces on one side of the edge, one over the other, are told by their
senses and not by their images, since both faces may store the edge at one end
of the chart. `inside_one_record` holds the two senses to be one, at the seam as
off it.

**A wall that closes at a corner refuses as it did**, and builds no body
(`EdgeUndescribed`, at the crease or at the arm that is not read there): that is
`a-spline-wall-with-a-corner-along-its-parting-line-refuses`. The corner is held to
the band over the reach. One whose greatest sine is half of ε over a metre is a
smooth wall's; one of 3 ε, in the band, and one past it are not.

The rows are in `crates/topo/src/boolean/one_record_seam_rows.rs` and
`crates/sweep/tests/a_pocket_in_a_closed_spline_wall.rs`.

## Driven

Walls parted at `(0, 0.5)`, volumes against integrals worked out apart from the
kernel, every mesh closed. Ten partners (a ball inside; a brick in the side,
through, and over a corner of the cap; rods through, askew and blind; balls of
0.3 and 1.5; an upright half space) on a straight and a bulging wall: all four
operations at 1e-9, `subtract` at 1e-6 and 1.37e-12. Of 120 cases 112 build
right and two are rightly empty. The other six are one pose, the 0.3 ball in the
straight wall's side, `FallbackExtentUnsupported`
(`interior-loop-cut-in`, GERM).
