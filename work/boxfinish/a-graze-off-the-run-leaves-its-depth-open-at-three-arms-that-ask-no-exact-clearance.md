---
id: a-graze-off-the-run-leaves-its-depth-open-at-three-arms-that-ask-no-exact-clearance
kind: issue
title: A graze off the run leaves its depth open on the record at three arms, where the run's own distance from the surface is not asked exactly
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`graze_window` (`crates/geom-brep/src/curve_face/pose.rs`) is handed a graze whose depth the
band leaves open, and asks whether the graze reaches the run. Where it does not, the answer is
`Apart`, which rests on no sign of the depth, and the depth stays open on the record. A box
that meets this is never certified, though no member of it is in doubt.

A conic against a plane no longer comes to that where the run stands clear: the run's own heights
are asked first (`arc_off_the_plane`), and a clear run is one verdict,
`EdgeFacePose::Clearance`. Three arms still can, by reading. No document was seen to meet
them.

- **A line against a cylinder** asks first (`off_the_wall`), by the middle's distance off the
  wall less half the drift. A steep run past the far side of its graze can stand clear and not
  show it. The exact distance is that of the run's nearest and farthest points from the axis.
- **A line against a sphere** asks nothing first. The run's nearest and farthest points from the
  centre say it exactly.
- **A conic against a quadric**, at its trough and at its crest, asks by the ball about the
  whole conic (`culled`), whatever part of it the run is. No exact bound over a run is known
  here.

**Closes when** each arm asks its run's own distance first, or it is shown why a loose one is
enough.
