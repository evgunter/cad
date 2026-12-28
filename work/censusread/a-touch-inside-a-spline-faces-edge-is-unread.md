---
id: a-touch-inside-a-spline-faces-edge-is-unread
kind: issue
title: A touch at a point inside an edge of a spline face is undecided: the face's normal is read at a foot, and a spline has none
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found 2026-12-26 (CENSUSREAD, `spline-face-direction`): a brick's corner on a
point inside a spline edge, one of whose faces is a net. The touch is sound, and
the verdict is `BoundaryCrossesItselfUndecided` with
`CurvedUnread::Unreadable`, whatever the edge's slope. The same body with a
cylinder for the net passes. The row is
`census::fitted_slope_rows::a_corner_inside_a_spline_edge_is_read_by_the_edges_faces`.

`tangent_sectors` in `crates/topo/src/census.rs` reads the face's normal at a
pass along an edge by `foot_normal`, which has no foot on a spline
(`face_normal::face_outward_normal_at_foot`). The edge's direction there is
read already, off the chart's normal at the edge's own image
(`census::ground::Sheet::on_chart`), so the normal that the sector lacks is at
hand.

## Done when

- The sector at a point inside a spline face's edge takes the chart's normal at
  the edge's image, by the same reading, and the row's touch beside a net
  passes.
- The reason that the row allows beside a net, and its *Not yet*, are gone.
