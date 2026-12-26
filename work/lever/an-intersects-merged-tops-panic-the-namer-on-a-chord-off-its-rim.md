---
id: an-intersects-merged-tops-panic-the-namer-on-a-chord-off-its-rim
kind: issue
title: An intersect whose two nearly flat tops merge panics in the naming of an edge along them
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## The finding

An `Intersect` node panics while its names are emitted
(`one_operand_chord`, `crates/editor-core/src/names/emit_topo.rs`):

> chord EdgeKey(16v1) between distinct faces of operand … lies off the one
> rim each pair of them shares, at a subtract or an intersect

It is not caused by leaving neighbours two: `30853b79e3`, before that
change, panics on the same document.

## The document

At ε = 1e-9, all lengths in ε. A wide bar, 8000 across and 2000 long, whose
top is two planes that fall from a ridge by 20 · `far` at each edge; and a
narrow bar 200 across that stands over the ridge and is longer at both ends.
Their `Intersect`:

| `far` | 0.3 to 0.5 | 0.7, 0.9 |
|---|---|---|
| | refuses: "a point's place along an edge, which a name rests on, is undecided" | panics |

In the result the two tops lie within ε of one plane and merge. The refusal
at the smaller size reads 19.5 · `far`, which is how far the wide top has
fallen where it ends and not where the narrow bar cuts it. So the chord
along a cut end is, as far as the numbers say, being held against the wide
bar's edge out at its far end. That is a reading of the figures and not of
the code: nobody has traced it.

At `far` = 3 the two tops stay two, and the intersect names its edges.

## What it asks

- The panic says that such a result cannot occur. It does, for a body that
  somebody can draw, so it is at least a typed refusal.
- The place of the chord is read within the part of the edge that the
  result keeps.
