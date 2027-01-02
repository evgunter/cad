---
id: main-red-a-seam-near-a-node-refuses-at-its-end-face
kind: issue
title: Main red: a seam three zeros off a node beside a rim refuses at an edge's end, where its row wants the crossing
status: open
opened: 2026-12-25
---

## Finding

`rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`
(`crates/sweep/tests/rim_star_nodes.rs:1340`, slow set) is red on main at
`d1dfda35f5`, at the default ε, run alone. "The square mouth, its seam 3 zeros off
the node, ∪": the second order refuses
`EdgeEnd(EndAtFace { operand: A, read: Plane })` where the row wants
`Crossing(OnEdge)`. The first order refuses `VertexOnVertex` as wanted.

Seen while verifying `bypiece/boolean-per-solid`, which fails it with the
same message. When it went red was not looked for. No other row was found
that names it as red.

- 2026-12-30 (HONEONE, comparing PR 12311's slow set with main): red on main
  at `6bdc3cc029`, at ε 1e-9, run alone, **with another message**. The square
  mouth at `z = y/2`, its seam 0.3 zeros off the node, `∪`:
  `[None, Some("ResultInvalid")]`. So one order of the operands builds and the
  other makes a result that the gate rejects, which is worse than the two
  refusals above. The nightly at `ea04d42367` (2026-12-29) did not have the row
  red at the default ε, so a merge between those two commits turned it. Not
  bisected.
