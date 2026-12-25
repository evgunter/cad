---
id: two-arcs-of-one-circle-find-their-shared-run-through-each-others-feet
kind: issue
title: Two arcs already decided one circle find their shared run through each other's feet, which climbs the identity ladder over a box
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by PR 9898, which decides a rim's two halves one circle at the
drive's scalar.

**What is there.** Once `one_curve` answers yes, `conic_conic`
(`crates/geom-brep/src/curve_pair/pose.rs`) hands `witnesses` two feet:
each end and middle of one span is evaluated as a point of space, and its
parameter on the other conic is found by that conic's foot
(`Curve3::foot`). The run is read from those parameters.

**What it costs.** At `Sym<Interval>`, opt 0, a pin of two half circles,
radius 0.5 ± 1e-4, alone:

| the pin | a rim's pair | the whole gate |
|---|---|---|
| turned an eighth about `(1, 0.3, 0.2)` | 4.6 s and 4.0 s | 9.8 s |
| the same, the pair left undecided (before PR 9898) | 0.15 s and 0.03 s | 1.2 s |
| upright | | 0.4 s |

Eight stack samples of the turned pin all stand in the identity ladder
under a foot's decisions. The pose is decided; the ladder is climbed for
a point of one circle being on the same circle.

**The question is needed.** Two halves of one rim meet at their two ends
and nowhere else, and an overlap is what the census has to rule out.

**A cheaper reading (inferred, not built).** On one circle a parameter of
one arc is a parameter of the other, turned by the angle between the two
seams and reversed where their normals are opposed. That is one angle for
the pair, read once off the two frames, and no point of space.

**What done is.** The turned pin's rim pairs cost about what the upright
one's do, with the same meetings at every scalar.

**2026-12-25.** The run is read by its length now
(`crates/geom-brep/src/curve_pair/runs_along.rs`): between the
nearest points of the second arc's two ends on the first's circle, in closed form,
and one foot of the run's own point, where there is a run. The feet of the
middles, and of the first arc's ends, are gone from it. The turned
pin takes 0.70 to 0.79 s, for 1.35 to 1.41 s before (three runs each).
