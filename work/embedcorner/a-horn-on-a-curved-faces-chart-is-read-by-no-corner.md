---
id: a-horn-on-a-curved-faces-chart-is-read-by-no-corner
kind: issue
title: The second-order horn reading reads a plane face's horn only; a kept horn on a curved face's chart is unread at any depth
status: open
opened: 2026-12-03
priority: P2
cost: M
---


## Finding

`injective.rs`'s `horn_leaves` reads a kept horn (`Tie::horn`, `Cusp`, on
this face) only where the face is a plane: its height of the other edge
over the read curve's graph is taken through the plane's chart as two
linear functionals (`horn_parts`). A horn tier 3 keeps on a cylinder's,
cone's, sphere's or torus's chart has no reading, and `graph_read` goes on
to `curve_onward`, which reads no cusp, so the cell is unpresented at
every depth.

## Evidence

None measured: every horn among the arm's witnesses is a plane cap's
(`embedcorner/second-order-arm-measure`, `TMP_ARM`). Filed from the code,
as the arm's scope.
