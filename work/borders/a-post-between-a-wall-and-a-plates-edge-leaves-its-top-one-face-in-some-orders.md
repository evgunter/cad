---
id: a-post-between-a-wall-and-a-plates-edge-leaves-its-top-one-face-in-some-orders
kind: issue
title: A post that touches a wall and its plate's edge parts the plate's top in two, and some member orders keep it one face, which passes validation and stops the mesher
status: open
opened: 2026-12-26
priority: P1
cost: M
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
