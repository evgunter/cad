---
id: main-red-two-slow-sweep-rows-at-a-lofted-barrel-and-a-rims-node
kind: issue
title: Main red (slow set): a seam near a node beside a rim is red at 7bb6d206eb
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---

Red on main at `7bb6d206eb`, at the default ε (`probe.yml` run 51742202802, `slow=true`). Not bisected.

- `sweep::all rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`: the square mouth, its seam 3 zeros off the node, `∪`. The rim's operand first answers `VertexOnVertex` and then `EdgeEnd(EndAtFace { operand: A, .., read: Plane })`; the rod first answers `VertexOnVertex` and then `Crossing(OnEdge)`. The poses are `work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`'s, whose table has other kinds for them.

The same run has `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` and `pinned_corners_at_the_loft_door::an_elbow_reads_alike_from_every_spelling` red, which have rows (`work/oneround/main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`, `work/embedsmooth/the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`).

The bossed barrel's shave was red in that run too, and has its own row, `main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join`.

## Closed (GREEN, lane B, round 9)

`rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order` turned at SPLICE's PR 10851 (`85f135e869d`, bisected locally at the default ε: green at `2154c9bc093` just before it). That PR reads an edge's end in the band's gap of a face as its vertex's (`EdgeEnd(EndAtFace { .., read: Plane })`) where it was read with a crossing's words, and says that no verdict moves. So the row is re-blessed with that reason: with the rod first, the square mouth reads `EdgeEnd` at every ε, and the foot reads it at the default ε and `Crossing(OnEdge)` at 1e-6 and the least ε. The bossed barrel was settled by SECT's PR 11095. The two siblings this row names stay on ONEROUND's `main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`.
