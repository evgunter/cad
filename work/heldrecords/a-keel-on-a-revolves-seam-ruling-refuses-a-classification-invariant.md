---
id: a-keel-on-a-revolves-seam-ruling-refuses-a-classification-invariant
kind: issue
title: A V-keel on the revolve's own seam ruling refuses ClassificationInvariant (edge-edge membership disagreement)
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam]
---

Found by `heldrecords/spell-parting` beside
`a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam`.

## What

The same solid cylinder revolved about `y`, less the straight V-trench
with its keel on the revolve's own seam ruling (`x = 2, z = 0`, the
profile's plane at angle 0), wall to wall, refuses in classification,
not at the gate:

> `Boolean { error: ClassificationInvariant { what: "edge-edge
> membership disagreement between the two solids" } }`

`ClassificationInvariant` is a kernel-defect refusal. The same on `main`
at `1ca10b399` and on the branch.

## Repro

As the sibling row, with the trench placed by
`axes_at([2.0, -0.5, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0])`: the
trench's keel is the seam edge's line, and its walls leave it into the
cylinder's material.

## Citations

- `crates/topo/src/boolean/recl.rs` `resolve_edge_edge`, the
  `"edge-edge membership disagreement between the two solids"` refusal.
