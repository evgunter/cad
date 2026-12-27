---
id: a-crease-that-goes-flat-at-its-end-keeps-a-vertex-where-it-is-split-there
kind: issue
title: A shared row split where its crease goes flat, and does not turn, stays two edges
status: open
opened: 2026-12-27
priority: P3
---


A shared row whose crease goes flat at its end and stays on one side, split
within the band of that end, comes back as two edges when the pieces could
join. DESIGN `[topology.conventions]` ends an edge where its crease **changes
sign**, so the vertex between them should go.

- **Where.** `joinable` (`crates/topo/src/boolean/edge_join.rs`): at a vertex
  whose faces read `Smooth`, a row joins only where it touches along its whole
  length (`geom_brep::touches_throughout`). That is a stronger condition than
  DESIGN's. The long piece here is a definite corner away from the vertex, so
  the answer is "not one edge", although its crease is of one sign on both
  sides of the vertex.
- **Not a regression.** Main before PR 11639 leaves the same vertex: it joined
  no row where the faces touch.
- **Found by** the review of PR 11639 (`review/PR-11639/report-2.md`, note 1,
  on `importgate/review-split-row-image`), by splitting the row there by hand.
  Four of 1302 split rows stayed split, all of this kind.
- **P3**: no operation is known that splits a row there, the body it leaves is
  sound, and tier 3's check 11 asks the same predicate, so it does not refuse.

**A cure** asks the sign of the crease on each side of the vertex: one definite
sign on both is one edge, two signs are two, and an undecided one refuses or
keeps the vertex as today.
