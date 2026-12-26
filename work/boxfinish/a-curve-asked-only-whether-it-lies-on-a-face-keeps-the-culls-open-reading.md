---
id: a-curve-asked-only-whether-it-lies-on-a-face-keeps-the-culls-open-reading
kind: issue
title: A curve asked only whether it lies on a face keeps the ball cull's open reading, which its answer does not rest on
status: open
opened: 2026-12-25
priority: P2
cost: E
---


**Read**, by the review of PR 10942. `carrier_pose` (`crates/topo/src/boolean/slit.rs`)
asks `curve_face::pose` whether a carrier lies on a surface. It answers `Off` alike for
`Apart` and for `Isolated`.

`pose` keeps the ball cull's undecided reading where it answers `Isolated`, since a member
that was culled would have answered `Apart` (`Cull::settle`,
`crates/geom-brep/src/curve_face/pose.rs`). To `carrier_pose` the two are one answer. So
the open reading decides nothing there, and it stops a leaf that is good.

Not measured: whether a driven document meets it.

**Done when** `carrier_pose` leaves nothing open that its `On` or `Off` does not rest on,
with a row over a box.
