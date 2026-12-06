---
id: graph-layered-layout
kind: unit
title: graph: a deterministic layered layout of the recipe graph
status: closed
opened: 2026-12-05
priority: P1
cost: H
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/layered-layout
closed: 2026-12-05
pr: 8405
---


Design: PR 8380 (G6) and `log.md` 2026-12-05.

A pure, deterministic layered layout, hand-rolled (`egui_graphs` is
force-directed), emitting box rectangles and routed edge paths as
values; no egui types. Input is an abstract DAG (node ids, in-layer
seed order, edges with a weight class), so it does not wait on
`graph-recipe-graph-model`.

- Layer = longest path from a source; every edge points down; long
  edges routed through the layers between.
- In-layer order seeded from evaluation order, then a FIXED number of
  barycentre crossing-reduction sweeps.
- Straightening weights solid (material/shape) edges above
  reference/observed ones. No named "spine" concept.
- Headless tests: every edge points down; no two boxes overlap;
  identical output for identical input; a chain of single-material-seat
  nodes (a fillet of a fillet) draws as one vertical line even when each
  link also has a reference in-edge; inputs differing only in values
  give the same layout.
- Acyclicity is the doors' guarantee: state it in the signature's doc,
  no run-time cycle check.
- Measure layout time at a few hundred nodes (the 165-body corpus
  document is the scale) and report it.

Review: single (FULL), Opus 5.5.

## Closed

PR 8405: `crate::graph_layout`. Its first FULL review found M1, a
solid chain bent by reference reads. The fix places each layer in two
stages, solid nodes first, and a delta review found it mergeable. The
residue, a long solid arrow bending a chain, is filed as
`a-long-solid-arrow-from-a-chains-base-bends-the-chain`. Box sizes must
not depend on values; that obligation is the pane's
(`graph-pane`).
