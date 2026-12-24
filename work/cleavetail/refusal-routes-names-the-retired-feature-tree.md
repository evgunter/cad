---
id: refusal-routes-names-the-retired-feature-tree
kind: issue
title: refusal_routes.rs names the retired feature tree as where a refusal renders
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: E
---


The viewer's feature tree is retired (GUI-DESIGN G6; PR 8538): a
refusal is said in its node's status at the top of Properties
(`crates/viewer/src/pane/status.rs`). The doc comment at
`crates/topo/src/boolean/refusal_routes.rs:2586` still says "wrapped as
the feature tree's" line. This is wording only: "the node's status".
Split from `ciw/comments-outside-the-viewer-still-name-the-feature-tree`,
because the path is on cleavetail's ground (`work.py territory`; other
programs share it).

## Closed (2026-12-24, tracker clean-up): merged into `comments-outside-the-viewer-still-name-the-feature-tree`

The same wording in one more comment. One sweep re-words them all.
