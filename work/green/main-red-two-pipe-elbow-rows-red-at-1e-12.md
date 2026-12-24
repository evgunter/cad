---
id: main-red-two-pipe-elbow-rows-red-at-1e-12
kind: issue
title: Main red at 1e-12: two pipe-elbow rows near a neutral point
status: open
opened: 2026-11-28
priority: P2
cost: M
---


Red on main at `0eb5971c29` at `CAD_TOLERANCE_EPS=1e-12` (CI's profile,
run locally by the refute-first lane, which found them red on its own
head at that row and then on main):
`a_pipe_unions_with_its_elbow::a_short_elbow_near_a_neutral_point_refuses_near_its_far_rim`
and
`a_pipe_unions_with_its_elbow::an_edge_ending_near_a_neutral_point_stops_where_its_distance_says`
(`crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs`). Both pass
at the default ε. The rows that last held them are closed
(`work/heldrecords/the-junction-side-reading-assumes-no-other-target-boundary-within-its-reach.md`,
`work/heldrecords/the-junction-end-window-refuses-in-a-belt-around-a-neutral-point.md`).
The payloads were not read. (boxfinish/refute-first)
