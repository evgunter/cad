---
id: the-node-boxs-hessian-splits-no-longer-earn-their-reads
kind: issue
title: NODE_BOX_SPLITS reads the node box's Hessian over 8×8 parts, and one reading passes every node, node-end and carry row since the jet is read from the cell nets
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Filed by the stage-2 lane of
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`, which
reads `φ`'s Hessian over a box from the wall's cell nets
(`NurbsBoxes::jet`) in place of `NurbsSurface<Interval>::ders` at a
wide parameter.

`ssi::node::NODE_BOX_SPLITS` (8) reads the node box's `∇²φ` as the
hull over an 8×8 grid of the box's parts (`krawczyk_split`,
`hessian_over`). Its reason was that one reading of the jet over a
wide box was too wide for the Krawczyk operator to contract, and
`node_rows::a_node_is_listed_and_carried_to_at_every_scale` named
`NODE_BOX_SPLITS` 1 as its red mutant. With the jet read from the
nets, its width over a box no longer grows with the wall's distance
from the origin (0.054 → 7.9e-7 at the origin over a box ±1/128), and
`NODE_BOX_SPLITS` 1 (a test-only env knob on the lane's build, not
committed) passes:

| rows | default ε | 1e-6 | 1e-12 |
|---|---|---|---|
| `node_rows` (20) | all pass | all pass | all pass |
| `ssi::certify::node_end_rows::a_chain_ends_at_a_node_only_where_its_end_is_at_the_node` | pass | pass | pass |
| `carry_rows` (6) | all pass | all pass | 5 pass; `a_rim_arc_is_carried_as_its_reading_fitted_it_with_its_pad_in_metres` hit the 900 s timeout, as it does at splits 8 and on main |

`a_node_is_listed_and_carried_to_at_every_scale` took 37 / 25 / 40 s
at splits 1.

## Done when

Either `NODE_BOX_SPLITS`, `hessian_over`'s grid and `krawczyk_split`'s
`splits` retire (which also removes `hessian_over`'s two unargued
endpoint reads named in
`six-endpoint-reads-6897-moved-into-node-and-critical-are-unargued`),
with the rim-arc row at 1e-12 run to its end at both first; or a
row is found that is red at `NODE_BOX_SPLITS` 1, and
`a_node_is_listed_and_carried_to_at_every_scale` (or that row) names it
as its mutant.
