---
id: a-wall-that-goes-round-is-read-to-part-by-its-chord
kind: issue
title: Two walls that bend one way are read to part over their whole chord, up to twice what they do
status: open
opened: 2026-12-30
priority: P3
cost: E
---

The parting of two faces is read as `sin θ·s − ½|κ_rel|·s²`, and their
thickness as `sin θ·s + ½κ·s²`, with `s` up to the shorter face's run
(`crates/geom-brep/src/parting.rs`; `FoldRead::thick`,
`crates/geom-brep/src/edge_wedge.rs`). `s` stands for how far the faces go
along their tangent plane, and the run is the straight distance from the
edge. On a wall that goes round, the second is the longer: a wall of radius
`r` gets no farther than `r` along the plane, and its run goes to `2r`.

- **What goes wrong.** Two walls of radius 1 that meet on a ruling at a kink
  `θ`, each half a turn round, are never farther apart than `θ`, and are read
  `2θ` apart. So a kink of 5 ε to 10 ε is a crease where it should be
  undecided. A cusp's thickness is over by the same share of its angle's
  part alone. A smaller kink still refuses, so nothing under 5 ε passes.
- **Where.** Only between walls that bend nearly alike and go round more than
  some 60 degrees: where they bend apart, the bend ends the reading first.
- **The fix.** Count a run no longer than the least radius that either face
  bends at across the edge: that leaves at most 15%, and `s·√(1 − s²/4r²)`
  is exact.
- **Priority.** Found by arithmetic while fixing PR 12084, and no body is
  known to show it, so it is under the P1 that a design page's gap has by
  default.
