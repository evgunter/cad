---
id: an-elbow-notched-on-both-sides-refuses-its-second-piece
kind: issue
title: An elbow notched on both sides of its bend takes one piece back and refuses the other, and so does one notched on a lean of 1.4 rad: a pair of its walls may cross in a loop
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

- **Notched at x > 0.1 and at x < -0.1** (the second to 0.3 rad, from 0.15 below). Either
  piece goes back first, at the right volume in both operand orders. The other then
  refuses in both orders: `CurvedPairUnsupported { site: InteriorLoopGuard }`.
- **Notched on a lean of 1.4 rad**: the union refuses so in both orders.

The pair is a cylinder and a torus, the two walls that go on in each other over the joint,
one of each part. Not traced past the refusal's name.
