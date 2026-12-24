---
id: two-pieces-that-touch-along-a-spline-walls-edge-are-not-read-at-rest
kind: issue
title: Two pieces of a body that touch along an edge of a spline wall refuse at rest, their sides unread
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A square loft of degree 1 with half-widths 1.4, 1, 1.4 at z = 0, 1, 2, cut
by the plane x = 1, which holds the waist's ring edge: the side above is two
wedges that touch along that edge, of volume 1.013331 together. Its finish
refuses `CoincidentWedgesOverlapUndecided { why: Curved(Unreadable) }`, at
the split (`SplitFinishError::ResultNotAtRest`) and at the boolean.

The gate asks whether the two wedges overlap (`census.rs`,
`curved_overlap_sides`), which needs each face's outward normal at a point
of the edge. `face_outward_normal_at` has no arm for a spline at a point
alone (`crates/topo/src/face_normal.rs`); `spline_outward_normal_at` has
one at a chart point, and an edge's stored image on the face gives that
point at the edge's own parameter. `curved_edge_at` holds the edge and the
parameter, so the reading has what it needs.

The refusal takes a right answer away. Before main was merged into the split's
branch (at `c5a4f5783`) the same cut gave two halves, the one above being two
separate solids of five faces each, 1.0133 together, and the one below one
solid of 10.6133. The planar twin, a prism over the bow (-1, 0), (1.4, 0),
(1, 1), (1.4, 2), (-1, 2) cut at x = 1, builds on both trees with the same two
solids above. So the target is that answer.

It refuses at eps 1e-6, 1e-9 and 1e-12, for the square loft of three stations
and for that of five (1, 1.4, 1, 1.4, 1). The likely reason for the change,
not traced, is PR 10300, which reads a spline and its copy run backward as one
curve; before it nothing would have read the pair.

A level cut at a station is another pose and splits: z = 1 and 2, square and
round, degrees 1 and 2, three to five stations, at the three eps.

2026-12-24: a loft's flat wall is a plane now, so the loft above cuts into the
two solids that this row asks for (`a_plane_splits_a_loft`,
`a_plane_holding_a_ring_edge_cuts_the_narrowing_and_only_touches_the_belly`).
The same row holds the refusal on nets. It is what a loft of bent walls meets.
