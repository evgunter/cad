---
id: the-new-space-predicate-is-spelled-inline
kind: issue
title: "Is a new_space()" has no home in editor-core: matches!(.., Node::Space) is spelled inline beside Node::is_space
status: closed
closed: 2026-12-24
opened: 2026-12-06
priority: P3
cost: E
---


Found by GRAPH (PR 8567).

`Node::is_space` (`crates/editor-core/src/node.rs`) holds of `World | Space`.
"Is this node a `new_space()`" has no method, so it is spelled
`matches!(.., Some(Node::Space))` at each site that asks:
- `crates/editor-core/src/refactor.rs`: the `is_space` closure in the split
  walk, the check in the `spaces_read` loop beside `.spaces_read(doc.node(id)?)`,
  and the arm guard `.is_some_and(|at| matches!(doc.node(at), Some(Node::Space)))`;
- `crates/editor-core/src/spoken.rs`: `matches!(self.node(node), Some(Node::Space))`.

PR 8567 gives the viewer one home for it (`viewer::graph::is_new_space`). It
replaces the viewer's own spellings (`DocSession::add_to_product`,
`tests/placement_target.rs`) and is what the graph, the rows' status and the
tests read. The predicate belongs beside `Node::is_space` in `editor-core`.
Once it is there, the viewer's copy can re-export it or be deleted.

The other `spaces_read` readers, `continuation.rs` (the delete hand-over's
`otherwise`) and `edit.rs` `walk_readers`, ask about any space definer, not
about a `new_space()`, so they need no change.

## Closed

`Node::is_new_space` is the one home. editor-core and the viewer both
read it, and the viewer's own copy is gone.
