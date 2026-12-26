---
id: a-crossing-read-in-space-is-handed-out-wider-than-the-zero-at-an-enclosure
kind: issue
title: At an enclosure the reader in space hands out a shallow crossing whose place is many zeros wide
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by `cpair/plane-instance-fine-band`. A touch in one plane is held to
its place: how far its box lies along the carrier is read in the zero
(`EdgePairPose::TouchSpread`, `crates/geom-brep/src/curve_pair/pose.rs`, "A
touch's spread"), since its readers match it by distance against the band. A
crossing that the two curves are given in one plane is held alike
(`Found::read_placed`, `crates/geom-brep/src/curve_pair.rs`). A crossing that
`curve_pair::meet` reads in space is not: `Found::read` asks how far the
candidate's box of a point is from each curve, and a box that lies along both,
as at a shallow angle, reads near.

At `Interval` and a band of 1e-12, over random lines, circles and ellipses
2 to 40 m in size, `meet` answered with a meeting's point up to 23 zeros wide
along one axis. Two lines and two circles do it, at sines of 1e-5 to 0.05. At
sines of 0.4 and more none was past one zero.

Nothing wrong was seen to come of it: a reader that decides a distance on the
box escalates. Whether a crossing's place should be held in space too, or
narrowed there first as `narrowed` does in one plane, is the question.
