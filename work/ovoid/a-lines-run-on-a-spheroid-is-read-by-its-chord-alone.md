---
id: a-lines-run-on-a-spheroid-is-read-by-its-chord-alone
kind: issue
title: A line's run on a spheroid is unread, so a root beside a span end that stands on the spheroid is placed by its chord alone
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: M
---


## The finding

`curve_face::carrier_distance::run_reading`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) reads a line's run
on a cylinder, a sphere and a cone in closed form (`ConvexLine`), and on a
spheroid answers `RunReading::Unread`. The end rule then reads the root's
chord to the end (`curve_face/cross.rs`, `place_by_runs`). So a line that
crosses a spheroid at a shallow angle, close by a span end that is within
the band of it, can have its root read `Inside`, and the end gets no
meeting. A box's edge is such a span.

**Read in the code, not measured.** The cone's line was the same, and read
`Inside` on 167 of 168 spans before it had a closed form.

## What would close it

A spheroid is convex, so a line's signed distance from it is convex along
the line, which is what `ConvexLine` rests on: greatest at an end of the
run, least at one point. The distance itself is a quartic's root, but the
run needs only a bound on each side, and both are written:
`geom::cover::to_spheroid` shows a point on, and
`geom::cover::off_spheroid` shows one off. The two part by a thirtieth of
the distance near the surface. A curved span's run has no such form, and is
`a-conics-run-on-a-spheroid-is-read-by-its-chord-alone`'s.

## Closed

The review of PR 11789 measured it: a brick with a corner within ε of the
wall was refused at most poses, and at 30:1 and past up to a sixth of them
ended in `ClassificationInvariant`, a kernel bug's refusal, where a sphere
built all 600. An edge's crossing beside its own end was placed inside it,
and no decision was recorded for it.

`ConvexLine` has the spheroid's arm (`SpheroidLine`). It bounds the run from
below by the planes that touch the spheroid beside the run's ends and its
nearest point. At 200 poses each, at 1:1.5, 1:30, 1:100, 100:1 and
10:1000, no pose ended in the invariant and 91 to 94 % built. The PR's second
review asked 150 at each ratio: all built from 1:10 to 30:1, 82 % at 1:100,
79 % at 100:1, 21 % at 1:0.01 and 13 % at 0.01:1. What refused was mostly the
side that an edge leaves on, whose curvature was read at the body's sharpest
place wherever the corner stood, and a ring's run on a spheroid face
(`join.rs`, `RingClosure::Chord`). The aslant cut opened both, and
`a_brick_with_its_corner_on_the_wall_is_cut_out` builds at every ratio.

A chord through the middle of the body was read as a run on its wall, since
the plane drawn from so deep touched nothing. There the pole's plane is
read.
