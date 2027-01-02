---
id: the-vertex-of-a-flat-over-a-ring-shaped-hole-moves-with-the-operands-order
kind: issue
title: a flat across a ring-shaped hole of a ball: the vertex on the flat's circle stands at the other end of the cut when the operands swap
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the review of PR 12306 (`review/pr-12306/report.md` on the
reviewer's branch): in 2 of 27 scenes, a ball with a ring-shaped hole
under the flat, swapping the operands of a meet or a join moves the one
vertex of the flat's circle to the other end of the meridian that cut it
in. Names, faces and volumes are the same, so no selection moves.

**Done when** the vertex stands at one end in either order, as it does
for the other holes (`a_flats_circle_keeps_its_vertex_in_either_order`).
