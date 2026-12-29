---
id: an-edge-on-its-pair-beside-a-net-is-not-restated-on-a-chart
kind: issue
title: An edge stated on its pair between a plane and a net refuses the merge where the two turn through flat along it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Found (the second review of PR 11433, 2026-12-29)

`keeps_its_chart` (`crates/topo/src/describe.rs`) keeps an edge between a
net and an analytic face where the two cannot be stated as a crossing, if
the edge rests on one of their charts. An edge that a cut or a union left
stated on its pair (`EdgeDescription::OnPair`) has no chart to keep. Where
the two faces cross it is restated as their intersection; where their angle
passes through flat along the edge that is refused, and so is the operation.

In twenty lofts split across and united again, at eps 1e-9, 48 such edges
were restated and two unions refused `EdgeUndescribed … TransversalityTube`:

| sections | s | r | scale (m) |
|---|---|---|---|
| 4, v-degree 3 | -0.45910570676152335, 0.45022986110846797, 0.5848850761448872, 0 | 0.4 each | 1 |
| 3, v-degree 2 | -0.2, 0, 0 | 0, 0, 0.6 | 100 |

(The outline is that of
`a-lofts-halves-refuse-their-union-beside-its-planes-on-the-section-budget`.)
The edges were matched to the refusals by count, not traced. The same two
lofts were not run with their flat walls kept as nets.

**The shape of a fix**: the edge restated on the net's chart by its
certified image there, and held to the analytic face over its length, as
`keeps_its_chart` holds an edge that rests on a chart already.

**Done when** both unite at the loft's volume.
