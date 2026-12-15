---
id: float-rounding-says-what-moving-a-lever-to-another-point-does
kind: ruling
title: Whether Float rounding says what moving a lever to another point does to its bounds
status: closed
opened: 2026-12-05
priority: P3
pr: 8315
closed: 2026-12-15
---


Raised by the link's unit (`the-links-cone-takes-the-departure-record`). A cone's sectors stand on their own apices, up to a tie apart, so a decision can compare things read at two points. Two designers agree on what the code does: the offset between the points is a term of the margin, charged at the distance, and an extent used at a point other than the one it was read at has its bounds widened by that distance (`geom_brep::EdgeReach::placed_at`); a ray's own reach never widens. They differ on whether `crates/geom-core/README.md`, "Float rounding", already says the second: "any point is sound provided the datum and its lever are read at the same one" either requires the re-read, with the widening being it, or assumes one point and is silent on moving. The PR adds one sentence that says it. The unit does not wait on the answer.

## Closed

Ev approved the sentence on 2026-12-12 (PR 8315); it lands with that PR.
