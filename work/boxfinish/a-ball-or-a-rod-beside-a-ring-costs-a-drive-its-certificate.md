---
id: a-ball-or-a-rod-beside-a-ring-costs-a-drive-its-certificate
kind: issue
title: A ball or a rod beside a ring costs a drive its certificate, though its radius says that they touch along no curve
status: open
opened: 2026-12-26
priority: P2
cost: M
---


The glue door has no reader for a torus and a carrier off its axis, which may
touch along a circle of the tube, so it leaves the pair unread wherever the two
faces' boxes meet (`bool_glue_pairs`). A witness that leaves a candidate unread
refuses the drive. That is sound, and it refuses ordinary documents, touching or
not.

**The document**: a rod of radius 0.3 and a ring of tube 0.25 about radius `1 + s`,
0.086 apart, their boxes overlapping. `∪`, and either one less the other, build at
`f64`, and each is certified at `s = 0 ± 1e-6` by one leaf where the drive does not
ask (main 1cb83f7bf8). With the drive's rule each refuses before any leaf. At
±1e-3 none certifies either way. Moved 0.1 in, so that they cross, the three build
and none certifies at either width. A ball in the rod's place leaves the same pair
unread at `f64`.

**Counted**: none of the 38 certified leaves of the cut sketches holds such a pair,
and none of the 35 corpus documents does at `f64`.

**A cheap answer that is true.** Off a common axis, a ball or a rod touches a torus
along a curve only if its radius is the tube's. Along such a curve the two share
their normals, so the feet on the core circle and on the rod's axis (or the ball's
centre) stay `|r - tube|` apart, on a segment square to both. If that distance is
not zero, the core circle keeps one distance from the axis or the centre, and the
pair is coaxial. So `r` decided unlike the tube's is `CoaxialRead::NoCurve` in
`coaxial_tangent` (`crates/geom-brep/src/pair_section/coaxial.rs`), for
`SphereTorus` and `CylinderTorus`. It does not hold of two tori: a ring through
another's hole touches it along a circle of its own tube with a radius of its own.

**Done when** the document certifies at ±1e-6 under the drive's rule, with a row for
the pair of equal radii, which stays unread.
