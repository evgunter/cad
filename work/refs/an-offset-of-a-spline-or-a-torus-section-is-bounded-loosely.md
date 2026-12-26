---
id: an-offset-of-a-spline-or-a-torus-section-is-bounded-loosely
kind: issue
title: An offset refuses across the whole bulge of a spline face, and near an extreme of a spline or a torus's plane section
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`topo::query::offsets` (`crates/topo/src/plane_offsets.rs`) bounds the
least and the greatest offset of an entity from both sides. Its module doc
says where the two agree, and names the two functions that decide it.
Elsewhere they part:

- **A face whose surface's crests are not read**, a spline's above all.
  From outside it is read by its cover, and from inside at its boundary
  alone (`face_support_below`, `crates/topo/src/cover.rs`). The gap is as
  wide as the face bulges past its edges towards the reference.
- **An edge whose cover is not exact**, a spline or a torus's plane section.
  From outside it is read by its cover, and from inside at points along it
  (`edge_support_below`). An extreme between two of those points is missed
  by the square of the spacing.

`GeomPred::Offset` therefore refuses, as
`SelectionRead::OffsetStraddle`, every length that falls between the two. A
length outside them is decided.

**Measured** (the review of PR 11359, 2026-12-26). A circle loft of radii 1,
1.5 and 0.8 over 2 m, a vase, is cut by the plane `x = −0.3` and measured
from the cut face: 120 of 480 lengths over `[−2.2, 0.2]` refuse for
`max_offset <` or `min_offset >`, and one refusal's enclosure is
`[−0.195, 0.398]`, 0.59 m wide. Whole vases, square lofts and a box with all
its edges filleted, measured from an end cap or the top, never refused at 100
heights each. A corner cut off a ring (R 2, r 0.5) parts by up to 0.34 m over
43 directions, and a cross-drilled rod by up to 2 mm; neither refused at any
of 12 lengths.

## Owed

The extreme of a spline edge along a direction to within the band, and of a
section of a torus (its critical parameters have a closed form), and for a
spline face the same over the surface. The lean's row
(`work/newverbs/a-spline-or-spindle-faces-lean-is-not-bounded.md`) wants
the neighbouring bound on a spline face's normal.
