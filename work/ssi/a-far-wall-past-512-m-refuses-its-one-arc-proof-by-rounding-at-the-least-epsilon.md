---
id: a-far-wall-past-512-m-refuses-its-one-arc-proof-by-rounding-at-the-least-epsilon
kind: issue
title: At the least ε a wall past 512 m refuses its one-arc proof in about a quarter of placings
status: open
opened: 2026-12-27
priority: P3
cost: M
---

The far wall of `crates/geom-brep/tests/plane_nurbs_readings.rs` (`CERTIFIABLE`,
cut by a plane, both moved out along `x`) has one rim at every place. At ε
1.37e-12 it is read at 60 places each from 20, 200 and 450 m, all of them. Of 150 places from
512.3 m to 537.8 m, main `c1b0de8e9ad` refuses 40:

> `TubeNotOneArc { rungs: 1, cause: EndUndecided { end: 0, .. } }`, with an
> invalid margin

With the march's correction taken in metres (PR 11815) it refuses 32 of the same
150: 13 that main refuses and 19 that it reads. So which place refuses is decided
by the last bits of the march's end, and not by the pose.

A coordinate past 512 m is spaced by 1.1e-13 m, a twelfth of that ε. By that the
proof's box at the tube's end cannot be told from the slice through it. That is a
reading of the numbers and is not traced: why the pose, which the door reads about
a point of its own, still meets the spacing there is not known.

It is a refusal and no wrong answer. The row
`the_plane_reads_the_section_its_lane_read` asks its wall at 520 m at the wider ε
alone.
