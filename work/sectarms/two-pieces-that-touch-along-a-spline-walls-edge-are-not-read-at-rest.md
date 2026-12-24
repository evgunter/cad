---
id: two-pieces-that-touch-along-a-spline-walls-edge-are-not-read-at-rest
kind: issue
title: Two pieces of a body that touch along an edge of a spline wall refuse at rest, their sides unread
status: open
opened: 2026-12-24
priority: P2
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

The same split passed the gate until main was merged on 2026-12-24. The
likely reason, not traced, is PR 10300, which reads a spline and its copy
run backward as one curve; before it nothing would have read the pair.
