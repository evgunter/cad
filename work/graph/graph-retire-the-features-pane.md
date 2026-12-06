---
id: graph-retire-the-features-pane
kind: unit
title: graph: retire the Features pane; the graph takes its dock slot; re-point drivers, tests and docs
status: closed
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/retire-the-tree
closed: 2026-12-06
pr: 8538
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

**From the PR 8412 review (orchestrator).** While the tree stands, two
things are drawn on both the tree row and the status, and this unit
removes the doubling:
- `status::verdict` paints the badge, an assertion's verdict and a
  clearance's equation on both;
- `node_status_ui` runs `session.tree_rows()` a second time each frame
  and keeps only one row.

When the Properties status is the only reader, it should read one node
rather than building every row. Also note that "accept updated version"
used to be a one-click control on a behind instance's row, and now
needs a select first. The graph box keeps the instance's
version-standing tone, so the box shows that an action is waiting.

**From the PR 8462 dual review (orchestrator).** The graph pane landed
beside the tree with two things written twice, which go with the tree:
- the selection-follow rule, in `pane/graph.rs` and in the tree's
  `TreeSaw` (the two copies already differ, and live in different
  stores);
- `DocSession::recipe_graph` repeating `tree_rows`' landed and none
  arms.

Once the tree is gone, the graph is the only reader of each.
