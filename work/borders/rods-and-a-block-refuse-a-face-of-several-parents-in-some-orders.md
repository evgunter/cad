---
id: rods-and-a-block-refuse-a-face-of-several-parents-in-some-orders
kind: issue
title: Two equal rods and a block refuse their names in some member orders, for a merged face of several parents
status: open
opened: 2026-12-29
priority: P1
cost: M
---

**Measured** at ε 1e-9 on the branch that closes `two-equal-rods-that-cross-square-refuse-their-intersect-as-a-kernel-bug`.
Two rods of radius 0.6, along z and along y, their axes meeting at z = 1, and a block that keeps one part of them, as one
intersect of three. The rods' seams are turned by 0, 20, 45, 90, 180 and 250 degrees each, and the block is one of six.

244 of the 1,296 results refuse, in 84 of the 216 scenes. In four scenes no order names. Without that branch the same
244 refuse, and 432 more as a kernel bug.

> name emission failed: no naming rule covers this construction; the recipe and its result are sound: union name the
> merged face of (…) cites faces of several parents, so it names no one face. There is no way through yet

| Block keeps | refusals |
|---|---|
| y > -0.3 | 88 |
| x > 0; x < 0; x > 0.2 | 52 each |
| y > 0; z > 1 | none |

The orders that take both rods first refuse most: 64 each of 216, against 39 with the z rod and the block first, and 19
with the y rod and the block first.

Three equal rods along x, y and z, all at 0, refuse so in 4 of 6 orders; the two that name take the z and the y rod first.

**By reading** (`Parents::cited`, `crates/editor-core/src/names/emit_union.rs`): a step's name for a merged face lists the
pieces of a wall in it. Where two faces of the finished body hold one of those pieces, the list is no one face's. Which
row still cites the step's face was not traced. The likely fix is that no row does, each being read off the finished body.

`two_equal_rods_that_cross_square_name_where_they_touch::a_block_beside_the_points_leaves_them_the_same_names_in_every_order`
holds two of the scenes, with how many orders refuse.

## Done when

Every order of each scene names, with one table.
