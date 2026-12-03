---
id: a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it
kind: issue
title: A corner whose curved edge is a chart row with no form past the vertex (projected, NURBS) refuses Structural, where the face's own boundary reads it by stopping at the vertex's column
status: review
pr: 8073
opened: 2026-12-03
priority: P0
cost: M
branch: embedchart/fold-back
---


## Finding

From PR 8050 (`embedchart/chart-image`). `present_curved` (`crates/topo/src/injective.rs`) refuses a corner run past the end of a row whose form is not defined there (`Pcurve::extends_past_span` false; `Structural`, `Stuck::at` the vertex). Every refusal of the two cone cavities (sf2b wedge, shell7 frustum) is that corner: cap `6v1` × cone `9v1` across the projected hyperbola `17v1` meeting a rim. The record is `measure/embedchart-chart-image/after/wedge-past.txt` on `embedchart/chart-image-measure`.

## What to build

What to build is decided in the carrier row's section "Decided: a corner reads a row only over its own span" (`curved-presentation-reads-plane-and-cylinder-images-only`, 2026-12-03):
- **The fold-back reading.** `O` does not advance past `V`'s column and is decided onto the face's side, so `R` stops at `V`'s column.
- **The one-run reading reached without the continuation**, for such rows.

Closed forms keep their continuation.

Both designer probes certify the corner pair:
- `embedchart/design-rpe-A` `27e36bd54` (`measure/design-rpe-A.md`);
- `embedchart/design-rpe-B` `6baa23e35` (`measure/embedchart-design-rpe-B.md`).

Neither probe is reviewed. The designers named the soundness gaps the unit must close; see `briefs/fold-back.md`.
