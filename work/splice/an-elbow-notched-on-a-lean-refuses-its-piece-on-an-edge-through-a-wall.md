---
id: an-elbow-notched-on-a-lean-refuses-its-piece-on-an-edge-through-a-wall
kind: issue
title: An elbow notched on a lean of 2 rad to its bend's plane, or on the outer side at 2.5 rad of bend, refuses its piece: an edge of one is read as going through a wall of the other
status: open
priority: P2
opened: 2026-12-29
---

The elbow is a circle of radius 0.25 swept along a line of 1 and then round a ring of
radius 1 through 1 rad. A notch takes what lies past a plane at 0.1 from the pipe's axis,
from 0.2 below the joint to a plane through the bend's axis at 0.2 rad. Its lean is the
angle of that plane's normal out of the bend's plane. Found by the review of PR 12243
(`crates/sweep/review_12243/rev12243.rs` on `splice/review-12243`, sets `chain` and
`sizes`), and the same on that PR's last state, at 1e-9. The cut and the common part hold
their volumes in every case here.

The union refuses `CurvedPierceUnsupported` in both orders for

- a lean of 2.0 rad (0.3, 1.0, 2.8 and -0.7 unite, 1.4 is
  `an-elbow-notched-on-both-sides-refuses-its-second-piece`);
- a bend of 2.5 rad whose section's arcs meet at 1.1 rad, notched on the outer side
  (x < -0.1). On the inner side it unites.

Not traced past the refusal's name.
