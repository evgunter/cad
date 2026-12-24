---
id: the-tree-shows-no-binder-a-family-is-yielded-from
kind: issue
title: The recipe graph shows no binder: a binder's nodes are ordinary boxes, with nothing grouping them
status: open
opened: 2026-12-06
priority: P3
cost: M
design: true
refs: [a-family-picked-at-a-one-body-seat-offers-each-member, a-family-read-at-a-body-seat-maps-implicitly]
---

The design of `a-family-read-at-a-body-seat-maps-implicitly` says the
viewer's "each member" offer "writes a binder the tree shows", and
`crates/viewer/README.md` ("The boolean tool takes N picks, or two
seats") repeats it. The tree has no binder grouping. `tree::rows`
(`crates/viewer/src/nodes.rs`) draws one `NodeRow` per recipe node, and
nothing in it reads `Doc::binders`, `Doc::yielding` or
`Doc::binder_indices`. So the nodes inside a binder (the pattern tool's
placement, an "each member" mirror, split or subtract) are ordinary
rows. Nothing groups them under their binder, says its index or its
domain, or marks which rows it yields.

**Owed:** the tree shows a binder: its index and domain, the nodes
inside it and its yields. How it is drawn (a group row, an indent, a
badge on each row) is a design choice. Weigh it before a lane builds it.

## The tree is the graph now (2026-12-24, tracker clean-up)

The tree pane is retired for the recipe graph (`crates/viewer/src/graph.rs`, `crates/viewer/src/pane/graph.rs`). The finding carries over: neither file reads a binder, so its nodes are ordinary boxes. What is owed is the same, with a group of boxes among the options.
