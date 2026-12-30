---
id: a-tool-that-fills-a-cavity-and-runs-past-its-wall-refuses-in-one-order
kind: issue
title: A tool that fills a cavity whose ridge lies in a face, and runs on into the material past one wall, refuses SectionLoopUndecided when it comes second
status: open
opened: 2026-12-30
priority: P1
cost: M
---

Found by the review of PR 12317. The block is a prism `z` 0 to 4 over the half
disc with corners at 0°, 40°, 110° and 180° on the unit circle about the origin
(a flat face through the origin), less the wedge from 40° to 110°. The tool is
the wedge from 40° to 180° at 0.6 of the radius, `z` 1 to 3.

| operation | is |
|---|---|
| block with the cavity ∪ tool | refuses `SectionLoopUndecided` |
| tool ∪ block with the cavity | the right body |

Main refuses the same. 16 refusals of this kind were counted over the review's
sets.

Why: the section loop with no region beside it is read by the direction out of
the tool's material (`crates/topo/src/boolean/join.rs`, `in_a_gap`). A tool that
runs past the cavity's wall covers that wedge of the block too, and the
direction points into the wedge or along its wall, where nothing is claimed.
Where the direction happens to lie in the gap, it builds.

**Done when** both orders give the body, for a cavity that leans either way.
