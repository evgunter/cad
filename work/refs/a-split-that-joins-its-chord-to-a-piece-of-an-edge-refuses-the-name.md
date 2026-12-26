---
id: a-split-that-joins-its-chord-to-a-piece-of-an-edge-refuses-the-name
kind: issue
title: A split whose section chord joins a piece of an operand edge refuses UnsupportedJoin (ChordWithPiece), so a slanted cut of one L-shaped part does not build in the document
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: reads/chord-and-piece
---

## Finding

A split joins each section chord with the operand edge that continues it,
since edges at rest are maximal. Where that edge is itself a piece, cut by
the same plane elsewhere, the join is named by nothing and the node refuses:

    Naming(UnsupportedJoin { edge, shape: ChordWithPiece })

(`crates/editor-core/src/names/emit_topo.rs`, `split_join_seam`'s caller).
The kernel's split builds the body.

One part is enough: the union of `[2, 2.5] × [1.5, 2.5] × [0, 2]` and
`[0, 2.5] × [1, 2] × [1.5, 2.5]`, split through `(0.5, 1, 1)` along
`(0, 1, −1)`, refuses. Of 150 random pairs of such two-block unions, each
assembled and split, four refused this way.

## Owed

A name for an edge made of a chord and a piece, or a statement of why there
can be none with its recourse.
