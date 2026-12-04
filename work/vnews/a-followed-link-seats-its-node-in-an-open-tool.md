---
id: a-followed-link-seats-its-node-in-an-open-tool
kind: issue
title: Following a node link selects it, and the selection feeds an open seated tool as if it were a pick
status: open
opened: 2026-12-04
priority: P1
cost: M
refs: [a-failed-boolean-says-so-only-in-its-tree-row, 8200]
---


Found by both designers weighing `a-failed-boolean-says-so-only-in-its-tree-row` ([ev] PR 8200), 2026-12-04; not yet measured by a test.

Every followed mention link (the tree's failure lines, `pane/features.rs` `FailureClicks::followed`; the poisoned-row pointer; the Checks links; OFFER's sentence links) becomes a select op, and an open seated tool takes that selection through `tools.rs` `on_node_pick` / `Tools::feed`. So with the boolean tool open, clicking a link to a node puts that node into the tool's picks. The failed-node badge PR 8200 agrees on adds one more such link.

The designers' agreed fix: following a link is navigation, not a pick. It selects (the tree scrolls, Properties shows the node), as Ev ruled on PR 7339, but never reaches an open tool's seats; only a viewport pick or a tree-row click feeds a tool. `on_node_pick`'s own doc already says seats take geometry the user clicked.

P1: a GUI defect that silently changes what a tool will commit.
