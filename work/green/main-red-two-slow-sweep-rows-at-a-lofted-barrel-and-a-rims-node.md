---
id: main-red-two-slow-sweep-rows-at-a-lofted-barrel-and-a-rims-node
kind: issue
title: Main red (slow set): a bossed barrel's shave and a seam near a node beside a rim are red at 7bb6d206eb
status: open
opened: 2026-12-25
priority: P1
---

Both are red on main at `7bb6d206eb`, at the default ε (`probe.yml` run 51742202802, `slow=true`). Not bisected.

- `sweep::all a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again`: "the boss shaves off" gets `JoinCarrierUnsupported { edge: EdgeKey(30v5), carrier: Nurbs, closed: false }`. Held by `main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join`, which has the other commits it is red at.
- `sweep::all rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`: the square mouth, its seam 3 zeros off the node, `∪`. The rim's operand first answers `VertexOnVertex` and then `EdgeEnd(EndAtFace { operand: A, .., read: Plane })`; the rod first answers `VertexOnVertex` and then `Crossing(OnEdge)`. The poses are `work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`'s, whose table has other kinds for them.

The same run has `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` and `pinned_corners_at_the_loft_door::an_elbow_reads_alike_from_every_spelling` red, which have rows (`work/oneround/main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`, `work/embedsmooth/the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`).
