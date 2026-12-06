---
id: three-fresh-name-ladders-for-a-new-index
kind: issue
title: Three ladders mint a fresh name for a new index or tool variable, each its own way
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Found by PR 8238's review.

Three functions each mint a name no variable of the document holds, each
with its own ladder:
- `crates/pncad-py/src/py/each.rs:108` `fresh` gives `k`, `k_2`, `k_3`, ….
  A binder's further indices take the stem plus their place, so a grid's
  inner index is `k1`.
- `crates/viewer/src/combine.rs:1582` `fresh_index` gives `k`, `k1`, `k2`, ….
- `crates/editor-core/src/checks/quieting.rs:326` `tool_name` gives a
  quieting tool variable's name, by its own scheme.

The same document therefore gets different index names depending on
whether Python or the viewer wrote the pattern, and a second Python
binder is `k_2` where the viewer's is `k1`.

**Done when** one kernel function mints a fresh variable name from a
stem, and the three call it. A row writes a binder from each door into
one document and reads the same ladder.
