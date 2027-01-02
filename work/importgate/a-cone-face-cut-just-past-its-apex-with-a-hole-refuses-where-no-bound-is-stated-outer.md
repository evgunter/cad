---
id: a-cone-face-cut-just-past-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer
kind: issue
title: step-import refuses a cone wall with a hole whose edge passes close by the apex, where the file states no bound outer, or every one
status: closed
opened: 2027-01-02
priority: P2
cost: E
closed: 2027-01-02
pr: 12431
---

Found by the review of PR 11932 (its sweep of sound cones).

A cone cut 0.1 past its apex along its axis, with a pocket in its wall, refused
as a ring that "depends on where the periodic seam was cut" wherever its file
stated every bound as `FACE_BOUND`, or every one as `FACE_OUTER_BOUND`.

The cut's edge turns about the axis so fast by the apex that two of its samples
stand over a quarter turn apart, and `chart::unwrap`
(`crates/step-import/src/chart.rs`) does not follow it.

## Closed

By the reading that closed
[`a-cone-face-through-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer`](a-cone-face-through-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer.md),
which takes no azimuth, and held by the same test.
