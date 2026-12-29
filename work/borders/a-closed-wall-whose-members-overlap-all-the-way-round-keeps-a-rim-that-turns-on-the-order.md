---
id: a-closed-wall-whose-members-overlap-all-the-way-round-keeps-a-rim-that-turns-on-the-order
kind: issue
title: A closed wall whose members overlap all the way round keeps two faces, and which rim is between them turns on the member order
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Witness

Two sectors of one cylinder of radius 1 and height 2, turned about its axis: A
from 0 to 200 degrees and B from 180 to 380. As a union they are the whole
cylinder, 4 faces in both orders, two of them its wall. Listed A, B the wall is
parted at 0 and 200; listed B, A at 180 and 20. So the names differ, on main
`de775e13e` too. A bore and a cone do the same, and so do three and four sectors
that overlap in a chain all the way round, or two with a third over one of
their joints.
These have one number of faces, edges and vertices in every order since PR
11252, and nothing refuses.

The edges and vertices can differ too. A half rod, z 0 to 2, and a rod of the
same radius, z 1 to 3, turned 1.3 rad, unite in six faces in both orders, with 12
edges and 8 vertices listed rod first and 13 and 9 listed half first: the outline
that parts the wall passes one corner more. Main `8be4fa1db06` has 7, 13, 8 and 7, 15, 10
(`crates/sweep/tests/a_ruling_lying_on_a_wall.rs`,
`a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`). A document
refuses that pose for a name in one order
(`work/borders/a-half-rod-and-a-turned-rod-over-it-refuse-their-names-in-one-order.md`).

The least pose where the counts differ, and the largest gap: a rod of radius 1
with its top at z = 2 and its bottom cut by z = 0.5 + 0.2x (`t`), and a rod of
the same radius from z = 0.5 to 2.5 turned a quarter turn (`r`). Faces, edges and
vertices, on main `8be4fa1db06` and since PR 11252, by the turn of `r`:

| Turn (rad) | main, t first | main, r first | now, t first | now, r first |
|---|---|---|---|---|
| 0, π | 9, 16, 9 | 7, 12, 7 | 5, 9, 6 | 5, 9, 6 |
| 0.4, 1.3, 1.5 | 9, 19, 12 | 7, 13, 8 | 5, 15, 12 | 5, 11, 8 |
| 2, 2.9 | 9, 19, 12 | 7, 13, 8 | 5, 13, 10 | 5, 9, 6 |
| π/2, 3π/2 | 8, 16, 10 | 7, 11, 6 | 5, 13, 10 | 5, 7, 4 |

No order has more cells than the same order had on main, but at π/2 and 3π/2 the two
orders are further apart: 6 edges and 6 vertices, against 5 and 4.

The line that parts the wall follows the first listed rod's rulings, steps along
a rim to the other rod's, and goes on. Each step is an arc and two vertices that
no answer needs: two straight rulings would part the wall. A user can pick such an
arc, and lose it by listing the members the other way. The row is
`a_rim_across_a_walls_ellipse_builds_every_op_in_both_orders` in the same file. A
document refuses most of the turned poses for a name, in one order or in every one.

## Why

Member walls that overlap are one face, and the step glues them
(`crates/topo/README.md`, `[topo.seams]`). Here that face would close on
itself, and no edge that an author wrote is left to keep its period open. The
merge refuses the glue that closes it (`Body::adopt_most` in
`crates/topo/src/merge_faces.rs`), so two pieces stay. The place where one's
copy ends is where the first listed member's wall does.

## A wall cut up and put back waits on the same thing

A rod cut into three equal sectors and united again has three faces on its wall
in every order, five in all, and in four quarters six. Main `2fbbdaef7aa` has
four in both, two of them the wall, and which rims are left turns on the order:
three sets of names for the thirds and four for the quarters. Every rim there is
one where two members' walls meet, and nothing says which of three equal rims
should go, so the rule keeps them all. One face with one seam is the only smaller
answer that no order shows in.

## Done when

The wall is one face with one seam at a place that the wall alone fixes, or two
at places that it fixes, and the names are the same in every order. An edge
with one face on both its sides rests only as a wrap edge today
(`describe_edges` in `crates/topo/src/boolean/ops.rs`), so a rim that becomes the seam would have to be
restated as one.
