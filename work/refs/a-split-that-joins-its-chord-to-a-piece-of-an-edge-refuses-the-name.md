---
id: a-split-that-joins-its-chord-to-a-piece-of-an-edge-refuses-the-name
kind: issue
title: A split whose section chord joins a piece of an operand edge refuses UnsupportedJoin (ChordWithPiece), so a slanted cut of one L-shaped part does not build in the document
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: reads/chord-and-piece
closed: 2026-12-26
pr: 11503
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

## Closed

The name was determined already: the edge is a chord of the face across from
the section, `SectionEdge { face }`, with its `Ends` where that face has
several (names README, N2, "An edge made by a closing join").

- **The operand edge was whole, and no piece.** In all of the refusals
  traced, the plane runs through an inside corner of the part. Each half then
  holds a stretch along the corner, between the section and one of the
  corner's two faces, so in neither is it the operand's edge any more. An
  unjoined stretch like it was named a chord already. The joined one refused
  because the reader asked which edges the join covered, and not whether the
  half still held both faces of any of them.
- **It refused in one facing of the plane only.** The half that holds a copy
  of the operand's edge named the same line a chord all along. A name may not
  turn on the frame of a split's plane (NS1).
- `JoinShape::ChordWithPiece` is gone, with its Python tag.
- `JoinShape::ChordBesideMergedFace` is gone too: a cover's shape no longer
  decides, so a line beside a merged face reads as any other. A shaft with a
  lug, cut through the corner between them, was its scene.
  `JoinShape::Outright` stays: a blend draws no section, so its edges are no
  chords.
