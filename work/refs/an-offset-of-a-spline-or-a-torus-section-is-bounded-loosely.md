---
id: an-offset-of-a-spline-or-a-torus-section-is-bounded-loosely
kind: issue
title: An offset refuses near the end of a spline or a torus's plane section, whose extreme nothing reads exactly
status: open
opened: 2026-12-26
priority: P3
cost: M
---


`topo::query::offsets` (`crates/topo/src/plane_offsets.rs`) bounds the
least and the greatest offset of an entity from both sides. The two bounds
agree to rounding on a line, a circle, an ellipse, and a face bounded by
those on any surface but a spline. Elsewhere they part:

- **A spline or a torus's plane section, as an edge.** From outside it is
  read by its cover, and from inside at 17 points along it and its
  vertices (`edge_support_below`, `crates/topo/src/cover.rs`). An extreme
  between two of those points is missed by the square of the spacing.
- **A spline face.** From outside it is read by its cover, and from inside
  at its boundary alone (`face_support_below`), so a face that bulges past
  its edges is bounded below by its edges.

`GeomPred::Offset` therefore refuses, as
`SelectionRead::OffsetStraddle`, a length that falls between the two, and
always refuses `min offset = v` at the true extreme of such an entity where
it is not at an end of it. A length outside the two is decided.

## Owed

The extreme of a spline edge along a direction to within the band, and of a
section of a torus (its critical parameters have a closed form), and for a
spline face the same over the surface. The lean's row
(`work/newverbs/a-spline-or-spindle-faces-lean-is-not-bounded.md`) wants
the neighbouring bound on a spline face's normal.
