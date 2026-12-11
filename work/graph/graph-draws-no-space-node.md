---
id: graph-draws-no-space-node
kind: issue
title: The recipe graph draws no Space node, so a space the tree listed as a row may be reachable from no surface
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: graph/space-boxes
closed: 2026-12-06
pr: 8567
---


The feature tree listed every recipe node except the world as a
selectable row, `Node::Space` included (`crates/viewer/src/tree.rs`,
`has_row`). The recipe graph that replaced it (PR 8538) draws no Space
as a box: `crates/viewer/src/graph.rs` `is_box` excludes
`Node::World | Node::Space`, and `arrows_into` drops the seats
`Doc::spaces_read` names. G6 says a box is one recipe node.

So a space is now selectable, renamable and deletable only where
another surface names it:
- the placement editor's target row names a placement's space
  (`crates/viewer/src/placement.rs`, `PlaceTarget::Space`);
- Properties offers "Into a space of its own" (`pane/properties.rs:764`).

Neither selects the space node itself. An orphan space, which nothing
reads, appears nowhere. PR 8538 did not check whether the viewport or a
link reaches one.

Fix: draw a Space as a box whose reads (the placements in it) are
arrows. That means `is_box` admits it, `arrows_into` keeps the space
seats under their own arrow class, and the corpus row
`the_graph_is_the_schedulers_dag_over_the_corpus`
(`tests/recipe_graph.rs:232`) stops filtering spaces. Otherwise, give
spaces another surface that reaches every one of them, orphans included.
