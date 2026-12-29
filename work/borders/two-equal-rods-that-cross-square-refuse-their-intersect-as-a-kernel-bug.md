---
id: two-equal-rods-that-cross-square-refuse-their-intersect-as-a-kernel-bug
kind: issue
title: The intersect of two equal round rods that cross at right angles refuses as a kernel bug, as drawn by default
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: M
---

**Measured** by the review of PR 11252 on main `b1163ca143b`, ε 1e-9. Radius 0.6, one rod along z from -1 to 3, the
other along y from -3 to 3, the axes meeting at z = 1. `A ∩ B` and `B ∩ A` both refuse:

> name emission found a kernel bug … the junction of the seam vertex of … was minted twice — names alias silently only
> over the kernel's dead body. There is no way through

The walls touch at two points, square to both axes. It refuses where a rod's seam runs through those points:

| Seam turns, degrees (z rod, y rod) | Intersect |
|---|---|
| 0,0 (as drawn by default); 0,45; 180,0; 90,90 | refuses |
| 45,45; 45,0; 90,0; 20,70 | builds, volume 1.152 = 16/3·r³ |
| 0,90 | refuses (main of 12-26) |
| 1,0; 89,0; 90,45 | builds (main of 12-26) |

It refuses at radii 0.5 and 1 too, with the crossing at z = 0.7, and with the z rod from 0 to 3 crossed at its middle.
Rods of radii 0.6 and 0.59 build, and so do the union and both cuts of the equal pair. It is no regression of PR 11053:
the build before it (`787ed6be33`) refuses the same two.

**Read from the refusal's words, and not traced:** the two touch points are given one name, since each is the meeting of
the same seams of the same faces.

P0: two plain bodies, a plain verb, the pose that a document has when nobody turns anything, and no order of the operands
that builds.

## Done when

The intersect builds in every row of the table and in both orders, the two points have names of their own, and each name
stays with its point when a radius, a length or a rod's place is edited.

## Closed

The cause was as read: two vertices where the same seams cross had one name in the step that makes them, and a second
vertex of a name was a fault there and not a tie. Now they tie in the step, and each is read by itself on the finished
body, as every other vertex is.

Every pose of the table builds in both orders. At 0,0 and 180,0 each point has a name: a seam between two halves of the
walls starts at one point and ends at the other, and its sense says which
(`crates/editor-core/src/names/README.md`, Vertices). In most other poses the seams look the same from both points, and
the two are one tied name.

"Each name stays with its point" holds for a radius, a length and a rod's place. A rod turned half way round takes each
half of its wall to the other side, and the names go with the halves that they cite. In the poses that tie, neither
point has a name of its own to keep. The rows are `two_equal_rods_that_cross_square_name_where_they_touch`.
