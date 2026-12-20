---
id: main-red-a-ray-beside-a-moving-silhouette-edge-is-set-aside-at-the-advance-not-the-edge
kind: issue
title: Main red: a ray beside a moving silhouette edge is set aside at the advance to the moving face, not at the edge
status: open
opened: 2026-12-20
priority: P2
cost: M
---


Filed by BOXFINISH's form-remainder-bound lane, running `topo`'s whole
suite on `boxfinish/form-remainder-bound`; red on main `1c29dd0c00`
alone (the lane's change switched off, then main's tree checked out).

`topo`'s
`side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`
fails at its first case (moving face 2, edge along 0, margin 0.002,
upright): the ray is set aside on face `5v1`'s
`side_at_infinity_advance`, enclosure `[−7796.06, 3.69]`, where the row
asserts it is set aside on `side_at_infinity_edge`. No wrong side is
read. The read door's first-order form gives the advance no narrowing
(its enclosure equals the value's to the last digits), so the advance
reads as wide as the plain value; when that changed on main is not
traced.
