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
that parts the wall passes one corner more
(`crates/sweep/tests/a_ruling_lying_on_a_wall.rs`,
`a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`). A document
refuses that pose for a name in one order
(`work/borders/a-half-rod-and-a-turned-rod-over-it-refuse-their-names-in-one-order.md`).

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
