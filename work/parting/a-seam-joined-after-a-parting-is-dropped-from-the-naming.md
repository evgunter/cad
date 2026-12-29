---
id: a-seam-joined-after-a-parting-is-dropped-from-the-naming
kind: issue
title: A seam that is joined after a slit's parting may be lost to the naming
status: open
opened: 2026-12-29
priority: P1
cost: C
---

Not shown by a run: found by reading, after the same line in the pipeline
turned nine rows of `emit_union_borders` red on main
(`a_seam_that_a_later_step_joined_still_divides` holds that one).

## What

The naming reads a seam that a join ended from its dead edge, through
`BooleanNaming::edge_joins`, to the edge that holds it, so the dead edge has to
stay in `BooleanNaming::seam_edges`. `merge_after_parting`
(`crates/topo/src/boolean/ops.rs`) drops every dead edge from that list twice:

- after the merge of the faces that the parting made one. The edges that the
  merge itself killed are gone for good, but a seam that the output stage's
  joins ended before is dropped with them;
- after its own join stage. That is the likelier fault: a seam which that stage
  joins into another edge is dropped, and nothing reads it through the join.

## Check

A document with a slit whose parting joins a seam, and its pieces read by name.

## Done when

A row holds such a document's names, and a seam that a join ended stays listed.
