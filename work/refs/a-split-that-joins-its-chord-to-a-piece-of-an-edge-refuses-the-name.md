---
id: a-split-that-joins-its-chord-to-a-piece-of-an-edge-refuses-the-name
kind: issue
title: A split whose section chord joins a piece of an operand edge refuses UnsupportedJoin (ChordWithPiece), so an ordinary cut of an L-shaped part does not build in the document
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## Finding

A split joins each section chord with the operand edge that continues it,
since edges at rest are maximal. Where that edge is itself a piece, cut by
the same plane elsewhere, the join is named by nothing and the node refuses:

    Naming(UnsupportedJoin { edge, shape: ChordWithPiece })

(`crates/editor-core/src/names/emit_topo.rs`, `split_join_seam`'s caller).
The kernel's split builds the body.

Two shapes, blocks on a half lattice, unions of two each, assembled and
split:

- `[2, 2.5] × [1.5, 2.5] × [0, 2]` with `[0, 2.5] × [1, 2] × [1.5, 2.5]`,
  beside `[1, 2.5] × [0.5, 2] × [2, 2.5]` with
  `[1.5, 2] × [0.5, 1] × [1.5, 2]`, split through `(0.5, 1, 1)` along
  `(0, 1, −1)`.
- Of 150 random such pairs, four refused this way, one of them with no
  contact record in the assembly at all.

It refuses at `da49fa7410` too.

## Owed

A name for an edge made of a chord and a piece, or a statement of why there
can be none with its recourse. Check first whether one part alone, with no
assembly, refuses the same way; the shapes above say nothing against it.
