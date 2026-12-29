---
id: a-loft-cut-in-three-takes-forty-five-seconds-to-unite
kind: issue
title: A loft cut in three takes up to 45 s to unite in a release build
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P1
cost: H
---

## What

One n-ary union of the three pieces of a square barrel (half widths 1, 1.2, 1
at z 0, 1, 2, cut at 0.6 and 1.3), alone on a 4-core cloud box, release build
with debug assertions, ε 1e-9:

| order | time |
|---|---|
| bottom, middle, top | 17 s |
| the two ends, then the middle | 45 s |

By stage, the pieces taken two at a time:

| stage | time |
|---|---|
| each cut from the loft | 0.3 to 0.6 s |
| bottom and middle, or middle and top | 1.7 s |
| the two ends, which do not touch | 10.5 s |
| bottom with middle, then the top | 1.4 s |
| the two ends, then the middle | 19.3 s |
| the finish of the whole | 0.02 s |

An n-ary union judges every pair first and then folds, so with the ends first
the 10.5 s is spent twice.

## Where the time goes

By stack samples of the slow stages (about ten in each):

- **the two ends**: all in the no-crossings pass, in the full section reading
  of two spline walls (`spline_pair::section_read`, `boundary_pass`). It is
  run on walls of neighbouring sides, which stand apart as the parts of them
  that the faces cover (`census::spline_faces_apart`) may show at once;
- **the middle against the two ends**: seven of ten in `point_in_solid_faces`,
  casting rays that are read against the spline walls, two in the same
  section reading, and one in the search for sector pairs.

## Done when

No union of three pieces of such a loft takes more than 20 s in release. The
first thing to try is to ask whether the two faces' parts stand apart before
the section is read, and to hand the fold's step what its judgement read.
