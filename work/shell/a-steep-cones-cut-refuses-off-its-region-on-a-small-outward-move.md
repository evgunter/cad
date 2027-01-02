---
id: a-steep-cones-cut-refuses-off-its-region-on-a-small-outward-move
kind: issue
title: A steep cone cut near its axis refuses an outward offset of a hundredth of its radius, its moved edge outside the region that was read
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by a review of PR 12078 (2026-12-28). Run, not only read.

A cone of radius 0.2 and height 1, cut at `x = 0.02` and the part past the
cut kept, refuses an outward offset by 0.002 with
`ReplaceFaceError::MovedEdgeOffRegion`. The hyperbola's vertex runs along the
axis many times farther than the move, and the region is sized by the slide
at the old edge's middle
(`a-moved-edges-region-reads-the-dihedral-at-one-point`, whose least sine
over the edge would hold it).

A cut whose tilt is close to the parabola's refuses for the like reason, in
the words "slides without bound" (`MovedEdgeCause::TangentDihedral`), at a
move of 0.08. Both refusals are typed, and the body is untouched.
