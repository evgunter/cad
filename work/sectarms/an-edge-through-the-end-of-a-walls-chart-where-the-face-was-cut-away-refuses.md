---
id: an-edge-through-the-end-of-a-walls-chart-where-the-face-was-cut-away-refuses
kind: issue
title: A brick set on a cut loft refuses Floor where an edge of it passes through a corner the cut took away
status: closed
branch: sectarms/a-spline-end-on-a-plane-is-met
pr: 10867
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
---

Found while driving cuts of lofted walls for PR 10531.

## What

A loft is cut by a plane and a brick is united with the cut face. The union
refuses `SplineCrossingUnsettled { why: Floor }` where an edge of the brick
passes through a corner edge that the loft had **before** the cut, on the
part that the cut took away. The kept wall still has its whole surface, whose
chart ends along that corner, and the refusal is read there, 1.0 from the
face's own boundary.

Main at 0b969fc281e, ε 1e-9. The lofts are a square barrel (half-widths 1,
1.4, 1 at z = 0, 1, 2, degree 2) and a round one (those radii), each kept at
x ≤ 0.3. The brick stands on the cut, from x = 0.3:

| brick: to x, y, z | square | round |
|---|---|---|
| 1.3, 0.5..2, 0.5..1.5 | refuses, edge A | builds |
| 1.3, -2..2, 0.5..1.5 | refuses, edge A | refuses, edge A |
| 1.3, 0.5..2, -1..1.5 | refuses, edge B | builds |
| 1.3, -0.5..0.5, 0.5..1.5 | builds | refuses, edge A |
| the same four at uneven numbers, to x = 1.07 | all build | all build |

Edge A runs along y at (x 1.3, z 0.5), and edge B along y at (1.3, 1.5).
Both lofts are 1.3 wide at those heights, so on the square barrel the edge
meets the old corner at y = 1.3, and on the round one the seam between its
two half walls at y = 0. The refusing face is a kept wall (A's `FaceKey(5v1)`
on the square loft, `FaceKey(3v1)` on the round one). Every brick that
builds holds its volume within its bracket.

So it takes an edge exactly through the old corner, to the walk's floor.
Round numbers do that, and so does a brick made to the loft's own width.

**Not brought by an open PR.** The heads of PR 10365 (001b2f913c0) and PR
10440 (a97091704b5) refuse the same five, on the same edges.

## Why

`geom_brep::curve_face::spline_face::isolate` finds an edge's meetings with
the wall's whole chart, and the face's trim is read afterwards, at each
meeting (`topo::boolean::reduce::spline_interior`). A meeting on the end of
the chart can't be proved to be one solution, since the surface stops there,
so its box goes to the floor and the walk answers `Unsettled::Floor` for the
whole edge ("a meeting on the chart's edge", in its own comment). Where the
corner is still an edge of the face, the boundary pass has read it first. Here
the face doesn't reach the corner, so nothing has, and nothing says that the
box is off the face.

`work/splice/a-meeting-on-the-charts-edge-nearer-a-spans-end-than-the-walks-floor-refuses.md`
is the same stop for a meeting past the end of the *edge*. This one is inside
the edge and off the *face*.

## What would close it

A box at the floor that is certified off the face, past the band of its trim,
holds no event of the pair, as one past the span's end holds none, and it
settles. One that the trim can't clear still refuses. The table's five
refusing bricks are the rows, with their volumes, beside an edge through a
corner that the face still has.

## What closed it

PR 10867. A box of the walk that is decided off the face, past the band, is
settled at any size, and not at the floor alone. At the floor alone the
round loft's two bricks ran out of budget, since the walk opens too many
boxes round a graze. The five bricks build at their volumes, both orders.

What still refuses, each with its row: an edge lying along the wall close
past the trim (`work/sectarms/a-spline-walk-along-a-trim-close-by-spends-its-budget.md`),
and one lying in a wall that is still there
(`work/sectarms/an-edge-lying-in-a-spline-wall-along-a-stretch-refuses.md`).
