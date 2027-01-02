---
id: main-red-an-upright-edge-through-a-cut-lofts-corner-meets-an-unread-ring
kind: issue
title: main red at 1e-9 and 1e-6: a brick through what a cut took from a loft refuses its join, a ring island on a spline face unread
status: closed
opened: 2026-12-27
closed: 2026-12-29
pr: 11975
priority: P2
cost: M
---

`sweep`'s slow row
`a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there`
(`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs:342`)
fails on main at `5e4db1abc3`, run alone at the default ε:

`f, Kept { x: 9.0, z: 9.0 }: Join(BooleanJoin(RingIslandUnread { face:
FaceKey(10v1), kind: Nurbs }))`

On PR 11816's branch, which holds that main, it fails with the same words at
1e-9 and 1e-6 and passes at 1.37e-12, where the file runs fewer of its shapes.
Which merge turned it red was not looked for.

**Closed by PR 11975**, which reads the ring; it lands with PR 11582, which
takes the pin out.
