---
id: an-arc-on-a-cone-a-few-bands-from-its-apex-refuses-its-pose
kind: issue
title: An arc a few bands long beside a cone's apex, within the band of the cone from end to end, refuses its pose
status: open
opened: 2026-12-30
priority: P3
cost: M
---

Found by the second review of PR 11300
(`analysis/splice/review-11300-second/lies.rs` on
`splice/review-11300-whole-unit`), in one random span of 40,000 at each ε.

An arc `6ε` long beside a cone's apex, at most 0.86 of the zero band off the
cone, refuses in band at `PoseRung::ApexSpread`, at ε 1e-9 and 1e-6. By C5
(`crates/geom-brep/README.md`) it lies in the cone: it is on it from end to end.
The pose reads the apex's rungs before it asks whether the span is within the
band (`crates/geom-brep/src/curve_face/pose.rs`).

Main refuses it too. No body with such an edge was made.

## Done when

The arc's pose is `Pose::Lies`, or the README says why the apex is read first.
