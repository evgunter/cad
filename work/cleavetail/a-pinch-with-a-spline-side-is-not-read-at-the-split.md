---
id: a-pinch-with-a-spline-side-is-not-read-at-the-split
kind: issue
title: A plane through an inner corner of a spline wall refuses: the split reads no direction for a spline edge at a pinch
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-25
pr: 10556
branch: restfront/spline-loops
---

A degree-1 square loft (half-widths 1, 1.4, 1 at z = 0, 1, 2) with the box
x > 0.3, y < 0.2, z > 1.5 cut out of it, split at ε 1e-9 by a plane
through the notch's inner corner on the wall, with the wall on both sides
of it:

| plane | split | boolean, against a box on either side |
|---|---|---|
| through (0, 0.2, 1.5), normal (0, −1, 1) | `Finish(ConeCornerUnread)` | both sides build; the one above does not mesh ("a triangle whose winding is inside the f64 rounding") |
| through (1.2, 0.2, 1.5), normal (0.2, −1, 1) | `Finish(ConeCornerUnread)` | not run |

The section pairs its runs and the join closes them. The finish then reads
the section corners that share the point
(`crates/topo/src/splitting/section_cones.rs`, `fusion_at`) off check 9's
departures (`validate::point_corners`), which have none for a spline edge,
and refuses. The message says there is no way through and asks for a
report as a kernel defect, which this is not. A planar notch of the same
shape has every direction read.

Found by `sectarms/a-plane-splits-no-loft-its-wall-reaches`; held by name in
`crates/sweep/tests/a_plane_splits_a_loft.rs`
(`the_cuts_that_refuse_do_so_by_name`).

## Closed (2026-12-25, PR 10556)

`validate::side` takes a spline edge's departure as it takes any other
edge's, its tangent at the vertex, so check 9 and the split's finish read
the corner. Both planes of the table split into two halves, at ε 1e-9,
1e-6 and 1.37e-12: each passes tier 3, the two volumes sum to the notched
body's, and each has the faces, edges, vertices and volume of the
boolean's cut (`a_cut_through_a_notchs_corner_on_a_wall_is_two_halves`).
Three of the four halves mesh. The fourth does not at 1e-9 and 1e-6, and
the boolean's does not either
(`work/tesslane/a-spline-wall-that-passes-one-point-twice-does-not-mesh.md`).
