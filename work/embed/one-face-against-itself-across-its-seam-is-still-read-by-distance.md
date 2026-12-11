---
id: one-face-against-itself-across-its-seam-is-still-read-by-distance
kind: issue
title: one face against itself across its seam, or a vertex it passes twice, is still read by distance
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

Found by the class sweep of PR 8359 (`embed/wedge-clears`), its hit 3;
**not measured**: no body is known to be read wrongly by it.

PR 8359 takes distance's power to convict away from two faces that
share an edge: in `crates/topo/src/clearance.rs`, `Bound::pair` sends
such a pair, once distance has not cleared it, to the embedding
certificate (`certify_pair_in` in `crates/topo/src/injective.rs`),
because two stations of faces that meet can sit within the band of
each other at points that are near on the body and not a crossing
(the flat cone on its base, `work/embed/main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band.md`).

One face against itself is the same shape and is not routed. A
periodic face (a cylinder's or cone's side, a sphere) meets itself
across its seam, and a face can pass one vertex twice (an apex, a
pinched loop). Two rectangles of that one face that hold no common
cell are still compared by distance, and a reading inside the band
between them convicts, though the face's two sides of the seam meet
there exactly as two faces sharing an edge do.

## What is owed

1. Measure first: a thin periodic face whose two sides of the seam
   part within the band a little way off it (the flat cone's shape,
   folded onto one face), in several poses, at both scalars. Does
   main, and does PR 8359's head, say `Crosses`?
2. If it does, the routing rule of `Bound::pair` is stated for what
   two cells' faces share along a curve, one face with itself across
   its seam included, and the seam's rows join the wedge's.

The same question for a vertex passed twice waits on the vertex-only
routing PR 8359 measured and held back (its hit 2).
