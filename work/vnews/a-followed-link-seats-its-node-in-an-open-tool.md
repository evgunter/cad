---
id: a-followed-link-seats-its-node-in-an-open-tool
kind: issue
title: Following a node link selects it, and the selection feeds an open seated tool as if it were a pick
status: closed
closed: 2026-12-04
opened: 2026-12-04
priority: P1
cost: M
refs: [a-failed-boolean-says-so-only-in-its-tree-row, 8200]
---


Found by both designers weighing `a-failed-boolean-says-so-only-in-its-tree-row` ([ev] PR 8200), 2026-12-04; not yet measured by a test.

Every followed mention link (the tree's failure lines, `pane/features.rs` `FailureClicks::followed`; the poisoned-row pointer; the Checks links; OFFER's sentence links) becomes a select op, and an open seated tool takes that selection through `tools.rs` `on_node_pick` / `Tools::feed`. So with the boolean tool open, clicking a link to a node puts that node into the tool's picks. The failed-node badge PR 8200 agrees on adds one more such link.

The designers' agreed fix: following a link is navigation, not a pick. It selects (the tree scrolls, Properties shows the node), as Ev ruled on PR 7339, but never reaches an open tool's seats; only a viewport pick or a tree-row click feeds a tool. `on_node_pick`'s own doc already says seats take geometry the user clicked.

P1: a GUI defect that silently changes what a tool will commit.

## Closed (2026-12-04)

A followed link is `SessionOp::Follow`: the session performs it as a select and `tools::Tools::feed` passes over it, so only a viewport pick or a tree-row click (`SessionOp::Select`) seats a tool. Every link door hands `Follow`: the status line, the Checks window's sentences, finding buttons and cells, the toolbar badges, the feature tree's mention lines and its pointer and repair lines, the Properties headings, relation entries, slot notes, `range?` readings, edit doors, the selection verdict and the source rows, and the View pane's names. `app::tests::a_followed_link_with_a_tool_open_selects_and_seats_nothing` and `pane::features`' `a_poisoned_rows_pointer_is_followed_and_never_the_rows_own_click` hold it.
