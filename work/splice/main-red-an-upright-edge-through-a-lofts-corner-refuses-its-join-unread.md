---
id: main-red-an-upright-edge-through-a-lofts-corner-refuses-its-join-unread
kind: issue
title: Main red: a brick whose upright edge passes a loft's corner refuses its union, the ring on the spline wall unread
status: open
opened: 2026-12-27
priority: P1
---

`sweep::all a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there`
fails on main at ε 1e-9 (`c6438114eef`, read by the second review of PR 11562):

> f, Kept { x: 9.0, z: 9.0 }: Join(BooleanJoin(RingIslandUnread { face:
> FaceKey(10v1), kind: Nurbs }))

(`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs:342`). Pose
`f` is the brick `(0.3, 1.3) x (0.5, 1.3) x (-1.0, 3.0)`, taller than the loft at
both ends, united with the whole square loft. The union is refused at the join,
since which way a ring winds on the loft's spline wall is not read. The poses
after it are not reached.

It fails the same on PR 11562's branch with main of 2026-12-27, about 20:55Z, merged.
Not bisected.

**Done when** the union is built and right, or the row says that this pose
refuses and names the row it waits on.
