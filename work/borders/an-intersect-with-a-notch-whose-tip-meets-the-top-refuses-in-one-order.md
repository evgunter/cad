---
id: an-intersect-with-a-notch-whose-tip-meets-the-top-refuses-in-one-order
kind: issue
title: An intersect of a block and a block with a V notch from below, whose tip meets the first one's top, refuses its names in one of its two orders
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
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

## Why

The point where the tip meets the top's rim is a vertex of both operands. The boolean
fused the two there, and then parted the vertex into one per side of the tip
(`crates/topo/src/boolean/slit.rs`). The naming read the copy as the vertex it was split
from, and not as what had fused into that one before. So the copy held A's keys alone,
and where the rim was B's it had no class to read. With `q` over `[1,5]` the point is
`q`'s own corner, and the copy did not know it.

## Closed

The kernel says of each copy that a parting makes how many fusions came before it
(`BooleanNaming::cone_splits`), and the naming reads the copy as all that its vertex was
then (`Fused::stands_for`, `crates/editor-core/src/names/emit_topo.rs`). A fusion made
after the copy is of the other cone alone. Pinned by
`a_notch_that_touches_a_top_names_in_every_order`: both orders of the two, and the six
with this row's third member, give one table with each name in one place.

**With a third member that cuts the tip, every order names now, but not alike**: a point
of the tip takes other names in some of them. That is
`a-third-member-that-cuts-a-notchs-tip-names-it-by-the-order`. Two notches whose tips
cross still refuse in some orders:
`two-notches-whose-tips-cross-in-a-top-refuse-in-some-orders`.

The groove that reaches a pocket's floor has another cause, and is
`a-groove-that-reaches-a-pockets-floor-refuses-its-names`.
