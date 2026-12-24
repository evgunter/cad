---
id: the-range-readout-does-not-name-the-node-a-budget-stopped-on
kind: issue
title: The range readout's budget floor does not name the node the search stopped on
status: closed
opened: 2026-12-20
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---

Left by `boxfinish/drive-totals`. A `Budget` refusal now carries the
node the refinement stopped on and what it was unsettled on
(`RefusalReason::Budget { kind, stopped_on }`, `StoppedOn` in
`crates/editor-core/src/drive.rs`; the range search sets it on every
depth and grid floor, `halves` in `crates/editor-core/src/range.rs`).
The viewer's sentence for a budget floor
(`crates/viewer/src/session/range.rs`, the `RefusalReason::Budget`
arms of the reason's wording) still says only the bound: "the search
halved this side as finely as it may (N halvings)". The
`ReadsNoVariable` arm beside it already names its node through
`by.node(..)`; a budget floor could say which feature the search ran
out of room to decide, the same way.

**Done when** the readout of a depth or grid floor names the node it
stopped on, or the program rules that it should not and says why.

## Closed (2026-12-24)

PR 10235. The readout ends "and Fillet 1 does not settle".
