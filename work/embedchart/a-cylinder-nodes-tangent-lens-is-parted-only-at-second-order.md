---
id: a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order
kind: issue
title: At a cylinder node where both ellipses are shared, the two faces are a lens pinched to the vertex, coincident to first order: only a second-order reading parts them
status: open
opened: 2026-12-03
priority: P1
cost: H
design: true
refs: [a-cylinder-node-reads-no-corner-of-its-two-ellipses, 8052]
---


## Finding

Split by the orchestrator from `a-cylinder-node-reads-no-corner-of-its-two-ellipses` when node-corner (PR 8052, head `325be1e81c`) read that row's other two corner kinds and left this one refused.

The case: two equal cylinders with meeting axes, tangent at a node, both ellipses shared at the corner. Each face is the wedge of its cylinder between the same two arcs, a lens pinched to the vertex and coincident to first order there. On node-corner's census door it accounts for 280 asks that still refuse (`bisector_nodes`, `verbs_germarms2`, `node_probe_rows`).

What node-corner's implementer found:
- The trace's `f₁ − f₂` (`y² − z²`) does **not** part the lens: it has the same sign on both faces.
- `s₁f₁ + s₂f₂`, with each sign read off its face, does part it, wherever each carrier has one strict sign on the other face's part of the cell. That separator vanishes on both arcs and quadratically at the vertex, so reading it needs a wedge presentation and a product (or Hessian) reading.

## The question

Either:
- build that second-order arm, which changes the `injective.rs` module doc's "second order … is not built"; or
- refuse the lens under a reason of its own, so it is typed rather than falling to `beside_curve`'s unread corner.

The orchestrator weighs this with designers before any unit is dispatched.
