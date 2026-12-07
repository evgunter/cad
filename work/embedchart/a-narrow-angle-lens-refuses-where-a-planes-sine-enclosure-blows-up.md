---
id: a-narrow-angle-lens-refuses-where-a-planes-sine-enclosure-blows-up
kind: issue
title: At a narrow angle (θ = 0.35) two of the equal rods' difference's four lens solids refused SecondOrder: a plane's sine enclosure over a one-arc presentation read [0, 5.6e16]
status: open
opened: 2026-12-05
priority: P3
cost: E
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-05, from review A's
probe (`embedchart/lens-pencil-review-A`, `49ec75171`, A-N1): the equal rods
with meeting axes (`node_operations(1.0, 0.35)`), `∖`, at f64. Two of the four
solids refuse `Uncertified { Vertex(V), SecondOrder }` at a node. There,
`plane_side`'s sine (the plane's rate across the arc over the one-arc
presentation, over `|n|·|leaving|`) enclosed `[0, 5.6e16]`: the norm of the
chart's leaving direction near the node took a near-zero bracket. That is a
false refusal from an enclosure artefact, not a lens the pencil cannot read.

The fix pass on PR 8236 reads each plane for its sign alone (its rate, with no
division by norms), so this bracket is no longer formed. Not re-measured at
θ = 0.35 on the sweep row: re-run review A's probe, and close this row if
every solid holds.
