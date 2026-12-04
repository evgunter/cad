---
id: a-horn-on-a-curved-faces-chart-is-read-by-no-corner
kind: issue
title: A kept horn on a curved face's chart, two of its edges leaving a vertex along one ray, is read by no corner, so a cell holding it is unpresented at every depth
status: open
opened: 2026-12-03
priority: P2
cost: M
---


## Finding

E7 promises second order where a face's two edges leave a vertex along one
ray (`docs/ERROR-DESIGN.md`, the local certificates). In `injective.rs`, a
corner of two curved edges reaches `graph_read`'s corner step through
`reading` (`Reading::Curve`). There the other edge, curved, is read with the
curve as one run (`curve_onward`), and only on a chart with no periodic
axis. A horn's two edges leave the vertex the same way, so they form a cusp
and no graph, and `curve_onward` reads none. On a cylinder's, cone's,
sphere's or torus's chart the corner is unpresented at every depth.

On a plane the same cells are read by the first-order readings once the
strut below the horn is read at second order. PR 8142 measured this: a horn
reading built there certified nothing the census door did not already
certify, and was dropped. That says nothing of a curved chart.

## Evidence

None measured. Every horn among PR 8142's witnesses is a plane cap's
(`embedcorner/second-order-arm-measure`, `TMP_ARM`). This row was filed from
the code at `5390a52f0`, deleted with the horn reader at `03e5df4c5`, and
restored by PR 8142's fix pass (review B, M5): its finding never depended on
that reader.
