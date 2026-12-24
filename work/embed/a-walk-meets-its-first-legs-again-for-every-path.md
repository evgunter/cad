---
id: a-walk-meets-its-first-legs-again-for-every-path
kind: issue
title: A station's path walk meets the same first leg with every edge again for each aimed path, 0.4 to 1 s a side beside a corner at 2 m
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Measured while `a-parallel-beside-the-crest-is-read-as-running-along-it` was
mended (branch `embed/a-torus-faces-side-is-read-in-milliseconds`), on the donut
parted at its top and bottom circles with a rod off the tube's centre, 2 m,
release.

**What is left there.** The rest ask takes 30 to 36 s against 13 to 15 s
without it, over several runs, and the sides that heads and rests ask are
nearly all of the difference. 26 of its
120 sides take over 0.1 s, 10 s in all, the dearest 1.0 s on the rod's wall and
0.76 s on a torus face. Each is decided, after 13 to 50 paths, at a station
beside a corner of the trim.

**Why.** `region::walk` tries the point's own legs and then eight paths for each
target. On a torus and on a ruled face every aimed path starts along the
point's own parallel, or its own meridian or ruling, so a walk has at most four
first legs. `region::offer` asks `region::meetings` of each edge again for each
path. A spline edge that ends near the leg costs 27 ms a meeting there (0.9 ms on
the same body at 20 mm), and where the first leg passes the corner in band every
path that starts along it pays that and fails alike.

**What would mend it.** One reading of a first leg against an edge for the whole
walk. Two things stand in the way:
- `meetings` reads the leg's end (`off_leg`, `Leg::along`, `Course::clear_of`),
  which each target moves. `OnSurface::meet`, which has the cost, does not.
- Each path is an attempt with a record of its own, and the attempt that answers
  owes its record what it read. A recording is spliced once, by design
  (`geom_core::k_stats::Detached` is not `Clone`). So the kept reading needs a
  way onto the record of the path that answers.

A sphere's aimed paths each start along a great circle of their own, and gain
nothing.
