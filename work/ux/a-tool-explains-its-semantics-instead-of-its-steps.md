---
id: a-tool-explains-its-semantics-instead-of-its-steps
kind: issue
title: the blend tool opens on a paragraph about stored selections, and commits a fillet without asking its radius
status: dispatched
opened: 2026-12-10
priority: P2
cost: E
refs: [a-disabled-pane-control-says-why-only-on-hover]
branch: ux/open-on-the-selection
---

## Finding

`Reshape a body` → `Blend tool…` opens with

> the picked edges freeze at commit: an upstream edit that adds an
> edge does not extend this blend, and one that removes a picked edge
> refuses on the node rather than shrinking it (only a deliberate
> rebind rewrites a stored selection)

(`crates/viewer/src/blend.rs:89`; the shell tool has its twin at
`shelltool.rs:70`), above the edge count. Then:

- `Select all edges` with the body selected in the graph does
  nothing; its hover says "click an edge or a face of the body first,
  and let it evaluate — a box picked in the graph does not say which
  body", though the selected box is a single body.
- The form has no radius field; `Commit blend` creates the fillet at
  1 mm.
- After commit nothing is selected, and the new node is below the
  graph strip's visible area, so finding it to set the radius took
  `Find a node` + Enter.

## Fix

One instruction line ("click the edges to round, then set the
radius"), the freeze note behind a "?" for those who care, a radius
field in the form, and the committed node selected. A body selected in
the graph is a body.
