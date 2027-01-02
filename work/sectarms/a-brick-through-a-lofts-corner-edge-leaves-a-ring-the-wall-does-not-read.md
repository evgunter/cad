---
id: a-brick-through-a-lofts-corner-edge-leaves-a-ring-the-wall-does-not-read
kind: issue
title: Main red (slow set, ε 1e-9 and 1e-6): a brick whose upright edge crosses a square loft's corner edge at one height refuses its union, RingIslandUnread
status: closed
opened: 2026-12-27
closed: 2026-12-29
pr: 11975
priority: P1
cost: M
---

`sweep::all` `a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there`
(`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs:392`) fails at
ε 1e-9 and 1e-6, in main's nightly of 2026-12-27 (`654cfd53fa`) and at
`6526a75adc` with PR 11815's change:

```
f, Kept { x: 9.0, z: 9.0 }: Join(BooleanJoin(RingIslandUnread { face: FaceKey(10v1), kind: Nurbs }))
```

**Closed by PR 11975**, which gives an edge of a wall its arc and so reads the
ring beside the cap rims. It lands with PR 11582, which takes the pin out: the
row builds all its poses at the three ε.

It is pose `f`, on the whole square loft: the brick `x` 0.3 to 1.3, `y` 0.5 to 1.3,
`z` -1 to 3, which stands past both caps. Its upright edge at `(1.3, 1.3)` passes the
loft's corner edge at `z` 0.5 and 1.5. The union should build at the closed form's
volume. The row stops at its first refusal, so which operand order refuses was not
read, and neither were poses `g` and `h`.

**At the least ε the row says nothing of this pose.** It asks pose `e` alone there
(`poses`), and `e` builds.

The row came to main between the nightlies of 2026-12-26 and 2026-12-27, so no
nightly has seen it green. Whether it was green where it landed was not read.

**The refusal has two sources in `crates/topo/src/chord_join.rs`**, and which one
speaks here was not traced: a face whose loop the ring lane does not read
(`run_loop_arcs`), and a spline wall on which no reference point has a foot
(`winding`). `re-homing-a-ring-on-a-spline-wall-refuses-where-the-new-face-holds-a-rim-edge`
is a row of the first kind, and the brick here cuts the wall across both of its rims.
