---
id: a-cut-at-the-level-of-a-line-touchs-end-refuses-unread
kind: issue
title: A cut at the level of a line touch's end refuses Unread where the end's edges are tangent there
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `reachhold/subtract-cuts-a-line-touch`. Loud, and pinned by
`sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`
`a_cut_through_a_touchs_end_keeps_it_or_refuses`.

## What

Two cuts exactly at the end of a line touch refuse `Unread`:

- **The round boss on a disc, its rim's vertices off the ruling, less a
  block whose lower face is at the touch's upper end.** The rim stays
  whole. Its top is tangent to the new edge that the block cuts in the
  disc's wall, and the two edges' meeting does not settle
  (`MeetUnread(Unsettled)`, `geom_brep::EdgePairPose::Basin`). With a
  vertex of the rim on the ruling, or for a square-ended rod, it builds.
  A level split there, or at the lower end, refuses on two edges the same
  way, in either order of the union. It builds with the disc's seam on the
  ruling.
- **Two discs that kiss along a ruling, split by a slanted plane through
  the touch's end at their tops.** The upper sides touch at that point
  alone, and the walls' record does not read there.

## Way in

For the first, each edge meets the line that the two walls are tangent
along at the same point, and each crosses it there. That reads the
meeting as the edge–face record's reading does
(`census/point.rs`, `edge_on_tangent_line`). A decision by the line in
place of the two edges' own meeting is a new reading for an edge–edge
record.
