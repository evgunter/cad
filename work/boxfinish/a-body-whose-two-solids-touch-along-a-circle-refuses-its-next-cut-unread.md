---
id: a-body-whose-two-solids-touch-along-a-circle-refuses-its-next-cut-unread
kind: issue
title: A body whose two solids touch along a circle between two cones refuses its next cut SolidsOverlap, unread
status: closed
opened: 2026-12-27
priority: P1
cost: H
closed: 2026-12-27
pr: 11982
branch: boxfinish/a-line-parallel-to-a-cones-generator-has-its-root
---

**Found** by the review of PR 11920. `f64`, default ε.

**The least document.** A plate `[0, 4]² × [0, 1]`, less a V-ring from below: the triangle
over (radius, height) (1, 1), (0.85, -0.5), (1.15, -0.5), revolved about the upright line
through (2, 2) and turned 0.3 about it. Its tip runs round a circle in the plate's top, so it
cuts a disc free: two solids, which touch along that circle and nowhere else. Then any
operation that reaches both near the circle refuses:

| next operation | answer |
|---|---|
| less the box `[0.8, 3.2]²`, over the whole disc | `SolidsOverlap { unread: CurvedPierceUnsupported }` |
| met with the box `[1.6, 2.4]²`, inside the disc | the same |
| less the upper half, or the lower | the same |
| a far corner cut, a box united | builds |

The right answers are one solid each for the first two (volume 0.64 for the second) and two
for each half. With a square hole, 0.2 wide, at (0.4, 0.4), at (2, 2) or both, it is the same.

**Main at 82484eb79a refuses the plate without a hole in the same words.** With a hole it
built the first cut one solid short, the plate and the disc joined along the circle, and then
three of these cuts came out right, as one solid has no pair to ask about. PR 11920 divides
the top there too, so the plate with a hole refuses as the one without does. In the review's
drawn chains 128 turns with the right number of solids on main refuse so with it, each a
second or later operation; in 342 more main's number was wrong.

**The reader that refuses.** `solid_pairs::refuse_overlaps` asks of every two solids of an
operand whether they overlap within the other's reach (`crates/topo/src/boolean/solid_pairs.rs`,
the ladder in its header). Here no rung says so:

- the certificate cannot part two solids that touch;
- the census at rest leaves two cones that meet along the circle undecided;
- no direction parts the two: the disc stands inside the plate;
- their own meet refuses. **The edge is the disc's seam ruling**, from radius 0.9 at the bottom
  to 1 at the top, and **the face is the plate's cone**, radius 1.1 at the bottom and 1 at the
  top. The ruling's upper end is on the circle, which bounds that face, and the pierce reader
  settles no such end (`CurvedPierceUnsupported`, `trim: None`).

The body holds the record of the two circles' edges, and the meet is not given it: each solid
goes in alone with its own records (`SolidPairs::part`).

**No open unit reads it**, by reading: PR 11907 reads carriers that touch along a curve, and
these two cones cross at the circle.

**Done when** the four operations above build, with and without the hole, with a row; or the
pair is read as touching by a rung of its own.

## 2026-12-27: the cause is a root, and not the touch

The reading above, that the ruling's end on the circle is what refuses, was not run, and it is
wrong. With slopes that differ inside and outside, the same circle and the same end, all four
operations build. In the symmetric V the disc's ruling runs parallel to a generator of the
plate's cone, and the line's roots on a cone have no lane for that
(`a-line-parallel-to-a-cone-generator-has-no-root-lane`). A quarter arc in place of the circle
does the same. A line, two wedges tip to tip, builds, symmetric or not.

**Left for this row** once the root is there: how many of the review's 128 + 342 turns remain,
and the pose 0.5 ε short of the circle with slopes that differ, which refuses
`CurvedPierceUnsupported` too.

## Closed 2026-12-27

**The cause above was wrong.** The ruling's end on the circle is settled: with a V that is steeper on one side
all four operations built before this. In a symmetric V the disc's ruling runs parallel to a generator of the
plate's cone, and `a-line-parallel-to-a-cone-generator-has-no-root-lane` was why it had no root. With the root,
rung 4 reads the pair as touching, and nothing in `solid_pairs.rs` changed. The four build, with and without the
hole (`a_disc_that_a_symmetric_ring_cut_free_is_cut_again`).
