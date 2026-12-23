---
id: graph-recipe-graph-model
kind: unit
title: graph: the recipe-graph model (boxes, classed arrows equal to Doc::upstream, cones)
status: closed
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/seat-class-and-model
closed: 2026-12-05
pr: 8403
---


Design: PR 8380 (G6) and `log.md` 2026-12-05. Builds on
`graph-seat-class-vocabulary` (same lane).

A pure vocabulary module `crate::graph` (no egui): `RecipeGraph::of(..)`
over the document and its evaluation.

- **Boxes:** one per recipe node that `Doc::upstream` schedules (World
  and space definers are not boxes), with the tree's per-node row data
  as the box model (label, status tone via the tree's single cause
  answer `tree::cause_row`, readout, placed badge); dimming from
  `Doc::unused`.
- **Arrows:** one per read, from `operand_reads` with seat name and
  seat class; plus the definition edges `Doc::upstream` adds that no
  operand seat accounts for, classed **observed**. Test: the arrow set
  equals `Doc::upstream`'s edge set on the corpus fixtures, so the graph
  cannot draw an edge the scheduler does not have.
- **Cones:** upstream (transitive reads) and downstream (transitive
  readers, the recompute cone; NOT the delete affordance, which
  splices). Reuse `relations.rs`'s `ReadIndex` for the inversion; no
  second one. Tested equal to the transitive closure.

Review: single (FULL), Opus 5.5.

## Closed

PR 8403. One deviation from the spec: the downstream cone is computed
from the graph's own inverse adjacency rather than from `ReadIndex`,
which is the same data without the re-filtering it needed.
