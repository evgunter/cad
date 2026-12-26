---
id: a-split-that-joins-its-chord-beside-a-merged-face-refuses-the-name
kind: issue
title: A split whose section chord runs on along operand edges beside a merged face of the operand refuses UnsupportedJoin (ChordBesideMergedFace)
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## Finding

`split_join_seam` (`crates/editor-core/src/names/emit_topo.rs`) refuses
`UnsupportedJoin { shape: ChordBesideMergedFace }` where a split joins a
section chord to operand edges, and the face across from the section is one
that the split merged out of several operand faces. The kernel builds the
body, so the refusal is a defect (names README, NS4).

No scene reaches it yet. About 2,100 random unions of two or four blocks,
each split, and 60 split pairs of unions, met it nowhere. An operand's
faces are maximal, so two of them merge outside the plane only where the
cut takes away what stood between them.

## The rule reaches it, on paper

The argument of
`work/refs/a-split-that-joins-its-chord-to-a-piece-of-an-edge-refuses-the-name.md`
holds here unchanged. The section bounds the whole edge, and descends from
no operand face, so no stretch of it is an operand edge in this half: it is
a chord of the merged face, `SectionEdge` of its `Merged` set, as an
unjoined chord beside that face is spelled already.

## Owed

A scene, and then the refusal's removal: with it gone the edge falls to the
chord pass. `JoinShape::ChordBesideMergedFace` and its Python tag go too.
