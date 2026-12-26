---
id: stage-one-of-the-plane-pose-classification-reads-a-far-wall-in-world-coordinates
kind: issue
title: stage one of the plane pose classification reads a far wall in world coordinates
status: open
opened: 2026-12-19
---


PR 9607 (U15, deviation 6). `pair_section`'s spline × implicit pose is
read about an anchor of the pair's own (`SplineImplicitPose::posed`,
`crates/geom-brep/src/pair_section/spline_implicit.rs:442`), but stage 1
of the classification (the hull and the door's decision, generic over
the scalar, `crates/geom-brep/src/pair_section/spline_implicit.rs:302`–`:369`)
still reads the stored, world coordinates. Stage 1 is certified at every
scalar, so this is a cost, not a soundness gap: a far pose's hull reads
carry the rounding of its coordinates and can escalate where the posed
reading would not.

No suite row is red on it, and the reviewers' far-pose battery met no
pose that stage 1 refused and the posed stages answered.

**Schedule**: after PR 9607 merges, oneround; do it only with a row that
shows a far pose stage 1 escalates and its posed twin does not.
