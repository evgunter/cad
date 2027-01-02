---
id: a-box-about-a-ball-on-a-rings-rim-keeps-a-walks-steps-that-its-members-drop
kind: issue
title: A box about a ring on a ball keeps the steps of a run's walk on its record where each member keeps the one answer
status: open
opened: 2026-12-28
priority: P2
cost: M
---


Found on PR 11972's local branch, and measured on main at f477e17e86f, ε 1e-9.

A solid turned about `y`, its side an arc of radius 0.2 from the circle of radius 0.5
in `y = 0` upwards (a ring's bead, `bead_on_a_ball` in
`crates/sweep/tests/a_conic_edge_keeps_its_curve_on_a_marched_pair.rs`), and a ball
that its lower rim lies on, centred 0.25 under the rim, its axis `off` along `x`.
Their union builds over the box `off` = ±0.2 ε at `Sym<Interval>` and at each member,
and the records part:

| `off` | verdicts | first verdict that differs from the box's |
| --- | --- | --- |
| the box | 2,070 | |
| −0.2 ε | 2,100 | 16: `EndRunRead::Throughout`, the box has `EndRunRead::OffAxis` |
| 0.062 ε and 0.2 ε | 2,105 | the same |
| 0 | 1,646 | 5: `FaceReadingRead::WindowHeld`, the box has `EdgeFacePose::Noise` |

`recorded_run` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) puts a run on
the record as one question where the walk decides it, and leaves the walk's own
verdicts where it does not. So the box left a run open there that the members
decide, and its reader answered another way. That is read off the code; which reader
was not traced. The member at 0 is exactly coaxial, and takes a reading that the
others do not.

**The box is not clean there**: it builds, and leaves readings open, `EndRunRead`'s
neighbours among them, so a leaf on it is split and not certified. Its members build
with open readings too, 29 at −0.2 ε and 8 at 0.

Over ±0.02 ε the box refuses, at `EdgeFacePose::TorusTilt`, where all four members
build.

**Done** when a box within the zero records what its members do.
