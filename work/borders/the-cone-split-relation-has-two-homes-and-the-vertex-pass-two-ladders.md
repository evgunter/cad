---
id: the-cone-split-relation-has-two-homes-and-the-vertex-pass-two-ladders
kind: issue
title: The vertex-naming pass may still spell a head on two routes, and Obstacles::records is a counter its callers thread by hand
status: open
opened: 2026-10-13
priority: P4
cost: M
---

Two shape debts from the review of PR 4958. Neither changes a name.

- **Two dispatch ladders in one pass: re-read before taking.** The two matches
  first quoted are no longer in `emit_topo::name_boolean_vertices`, which now
  builds its `Crossing`, `EdgeCrossing` and `Seam` heads directly. Whether one
  head is still spelled on two routes is unchecked.
- **A counter threaded by hand.** `names::borders::Obstacles::records` counts
  the booleans recorded, so that a discard's dead boundary edges key as
  `(record, operand, edge)`. Every caller has to record in order for the key to
  mean anything. The record index could come with the record it keys.

The third, the cone-split relation's two homes, is fixed: `topo::ConeCopies`
holds it, and `emit_topo::Fused` reads it.

Take them when the vertex pass is next opened. Each stands alone.
