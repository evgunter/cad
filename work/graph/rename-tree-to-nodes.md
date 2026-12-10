---
id: rename-tree-to-nodes
kind: issue
title: Rename the viewer's tree module and TreeRow to nodes, and reword the comments that still say tree row
status: open
opened: 2026-12-06
priority: P3
cost: E
---


The feature tree is retired (PR 8538), but its vocabulary stays as the
node-row model: `crates/viewer/src/tree.rs`, `TreeRow`,
`DocSession::tree_rows`, `tree::Headline`, `tree_badges.rs`. About 130
viewer comments still say "tree row" or "the tree" for a `TreeRow`
value or the rows (`rg -i 'tree row|the tree\b' crates/viewer`).

Rename the module to `nodes` and `TreeRow` to `NodeRow`, and reword
those comments. Keep the test names that `work/` cites
(`every_standing_door_in_the_viewer_reads_the_trees_answer`), or update
their citers.
