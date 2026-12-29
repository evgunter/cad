---
id: a-post-between-a-wall-and-a-plates-edge-leaves-its-top-one-face-in-some-orders
kind: issue
title: A post that touches a wall and its plate's edge parts the plate's top in two, and some member orders keep it one face, which passes validation and stops the mesher
status: closed
opened: 2026-12-26
priority: P0
cost: M
closed: 2026-12-29
---

## Scene

A `Union` of three, `f64`, ε 1e-9, through Python, on main at `260007cb36`:

- `block`: x from 0 to 4, y from 0 to 3, z from 0 to 4;
- `plate`: x from 0 to 6, y from -1 to 0, z from 0 to 4;
- `post`: the square with corners (5, 1), (6, 2), (5, 3), (4, 2) in x and z, y from 0
  to 3. Its corner line at x = 4 lies on the block's wall, and the foot of the one at
  x = 6 on the plate's edge.

So the post stands across the free strip of the plate's top and parts it in two faces.

| order | faces | edges | `validate`, `validate_pseudomanifold` | mesh |
|---|---|---|---|---|
| block, plate, post | 14 | 32 | pass | builds |
| plate, block, post | 14 | 32 | pass | builds |
| plate, post, block | 14 | 32 | pass | builds |
| post, plate, block | 14 | 32 | pass | builds |
| block, post, plate | 13 | 31 | pass | panics |
| post, block, plate | 13 | 31 | pass | panics |

`Union [Union [post, block], plate]` is as the last. The panic, in
`crates/mesh/src/tessellate.rs`:

> internal error: entered unreachable code: side (15, 18) is an edge of 1 triangles of
> faces [...], not two, on a finished body

The volume is 78 in every order.

## What is wrong

- **The body.** Two regions of the plate's top are held as one face, where the plate is
  folded in after the two that touch. Read off the counts and the place, not traced.
- **The validators.** Both pass it.
- **The mesher** stops the whole evaluation of a mesh with a panic, and no typed refusal.

With the post in two parts, some orders of four and five members do the same, and
others refuse ("a corner of the second solid touches a face of the other solid beside
one of its corners lying along that face"). Found while curing
`two-pockets-that-touch-a-blocks-walls-refuse-as-the-tools-of-one-subtract`, which does
not change it.

## Done

When all six orders give the body of 14 faces, and a face of two regions does not pass
validation.

## Closed

Cause: where the plate comes last, its top is cut by the outline of `block ∪ post`, which
touches itself on the wall's line and touches the plate's edge. The join leaves one cycle
that runs through both points, the contact is recorded, and a recorded touch passes.

A boolean divides such a planar face now, at the points that its records state
(`crates/topo/src/boolean/cut_apart.rs`). All six orders give the body of 14 faces and one
set of names (`crates/sweep/tests/a_face_is_one_region.rs`, and
`a_union_that_cuts_a_face_apart_at_a_point_decides_alike_in_every_member_order` in
`crates/editor-core/tests/union_member_orders_decide_alike.rs`). The same step joins a
hole that touches its face's outline: two orders with the post short of the plate's edge
refused a valid body before.

The other half of *Done* is `the-gate-admits-a-face-of-two-regions-that-meet-at-a-recorded-point`,
and the same shape on a curved face `a-curved-face-cut-apart-at-a-point-stays-one-face`.
