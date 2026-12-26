---
id: an-intersect-with-a-notch-whose-tip-meets-the-top-refuses-in-one-order
kind: issue
title: An intersect of a block and a block with a V notch from below, whose tip meets the first one's top, refuses its names in one of its two orders
status: open
opened: 2026-12-25
priority: P1
cost: M
---


Found by the review of the slits' rows. Main refuses it alike.

- `p = [0,8] × [0,6] × [0,2]`;
- `q`, a prism over `y` in `[-1,7]` on the polygon in x and z `(-1,-1) (2,-1) (3,2)
  (4,-1) (9,-1) (9,3) (-1,3)`: a block with a notch from below whose tip runs along
  `x = 3, z = 2`, in `p`'s top.

`I(p, q)` names and `I(q, p)` refuses: "a crossing's edge has no piece the boolean
classified at the crossing". With `q` over `[1,5]` only, it is `I(p, q)` that refuses.
Slants that differ, and a `q` that ends inside `p` in x, refuse in one order as well.
With the tip at `z = 1.5` or `2.5` both orders name, so it takes the exact touch.

A third member, the block `[-1,6] × [-1,8] × [-1,4]`, gives 3 refusing orders of 6.

The same words refuse a groove from below that reaches the floor of a pocket and runs
past the pocket on both sides, in both orders: `p` 3 high, the pocket
`[1,7] × [1,5] × [1,4]`, the groove `(3,1) (2,-1) (4,-1)` over `[-1,7]`.

Not traced.
