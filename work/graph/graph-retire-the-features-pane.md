---
id: graph-retire-the-features-pane
kind: unit
title: graph: retire the Features pane; the graph takes its dock slot; re-point drivers, tests and docs
status: parked
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
blocked_on: [graph-pane, graph-status-in-properties]
---


Design: PR 8380 (G6). Lands only after `graph-pane` and
`graph-status-in-properties`, so no duty is ever homeless.

Remove `Pane::Features` and `pane/features.rs`; the graph takes its
dock slot. Re-point drivers and tests (`examples/drive.rs` `tree`
command kept as a text dump named `nodes`; `tests/tree_shape.rs`
retired for layout rows; `tests/tree_badges.rs` censuses to boxes and
Properties). Reword G4, GQ2, GQ6, GQ7 in GUI-DESIGN, DESIGN.md's Band 2
"Feature tree UI" and viewer crate-table rows, and the README sections
that cite the tree. CHROME's ground: announce on `work/chrome/log.md`.
Closes `the-tree-view-nests-a-nodes-inputs-under-its-consumer`.
