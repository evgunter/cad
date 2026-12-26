---
id: a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner
kind: issue
title: A join of two edges on two near-parallel planes takes back a real corner, so a cut hands out a body with a vertex missing, or refuses a legal one
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P0
cost: M
refs: [an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere]
---

Found on 2026-12-26 by reading `joinable`, while tracing the row in `refs`, and then reproduced on `4ba29aa4ab`.

## What happens

`joinable` (`crates/topo/src/boolean/edge_join.rs`) takes two straight edges as one line where both store the `Intersection` of the same two planes. It reads no carrier, since two planes that cross share one line. Two planes that lean apart by a fraction of eps lie within eps of each other over a wide strip, and edges on different lines of that strip all certify as their `Intersection` (the row in `refs`). `join_one` then removes the vertex between two such edges, and draws one chord between their far ends.

- **Nothing after it sees the error in the edge alone.** The chord's two ends are within eps of both planes, so all of it is, and it certifies. Tier 3 asks the same `joinable` which vertices are left to join, and reads no corner that has gone.
- **As a solid the body stays within eps of the right one.** The two planes are within eps of each other all over the triangle that is cut off. What is wrong is the boundary: a vertex and an edge are gone, the edge that is left runs far from where the faces meet, and each of the two faces has the wrong outline.
- **Where something stands in the cut-off triangle, a legal cut refuses.** A ring there is outside its face's new outline, and an outline that bends round a void is crossed by the chord.

## The bodies

A is a slab whose top leans 0.3 eps per unit (z from -1, x from -L), united with a wall [.., 2] x [0, 1] x [-1, 1]. The two meet along (1, 0), P, (1, 1), so the interface has a corner at P. B is the wall's top half. A minus B has a floor at z = 0 that meets the leaning top along two edges, with P between them.

| Pose, L = 50 and 200 | A minus B, before the fix | With the join held back there |
|---|---|---|
| P = (1.5, 0.5), a right angle | builds, tier 3 green, 10 vertices, P gone | 11 vertices, P there |
| P = (1.3, 0.5) | the same | the same |
| P = (0.5, 0.5), the wall's point in the slab | the same | the same |
| each of these with a level slab beyond the wall | the same | the same |
| P = (1.5, 0.5), a hole through the slab at [1.1, 1.3] x [0.4, 0.6] | refuses, `RingOutsideOuter` | builds, right volume |
| the same with a post there | refuses, `RingOutsideOuter` | builds, right volume |
| P = (1.5, 0.5), the slab bent round a void at x = 1 | refuses, `LoopCrossesItself` | builds, right volume |
| a square post inside the slab, cut off flush | refuses, `DescriptionUncertified` (a span of no length) | builds, all four corners |

- "Right volume" is against the volume computed from the outlines. In the poses that built, the volume is off by 9e-11 at most at eps 1e-9 (52 in all), which no reading at eps can see.
- The answers are the same at eps 1e-9, 1e-6 and 1.37e-12, with the lean scaled. The last column was run at 1e-9 alone.
- The last column is a control and no fix: a temporary test in `joinable` that refuses a planar join whose vertex stands off the chord. It shows that the join alone makes each of these.
- A print in `join_one` shows that it joins at P in the first pose, with both edges storing `Intersection` of the leaning top and the floor.
- **The wrong body goes on.** It was an operand of three more cuts, and all of them built, tier 3 green. A cut through the corner that should leave the leaning top's tip (11 vertices, with the level slab) gives 8.
- **B minus A** is empty, as it should be.
- **A split by z = 0 does not reach the join.** It refuses these bodies before it, `ConsecutiveOnSectors` at P, with the control or without. That is `work/splitdoor/a-split-refuses-where-a-face-within-the-band-of-the-plane-turns-a-corner-on-it.md`.

## The fix

PR 11488. The pair fixes the line of two such edges unless one of their three vertices is shown to stand off the line that the two planes meet in (`geom_brep::off_the_planes_line`), as far as the run's rounding reach can say. Where one is, the join reads each edge on the other's carrier, as it does for two edges that store `OnPair`: on it, they join; off it, the vertex stays; in band, the join refuses. Tier 3 asks the same predicate. The poses are pinned in `two_long_tops_beside_a_wall` and `one_line_of_two_shallow_planes_is_one_edge` (topo).

**Closed for eps from 4.6e-11 on, for the poses above**, whose corners stand 0.3 eps and more between the planes. In general a corner that stands `f·eps` between them stays from 1.37e-11 / `f` on. Below that it is lost as before, so at 1.37e-12 every pose above gives what the middle column says. That is `work/topo/a-corner-of-two-planes-closer-than-the-rounding-budget-is-still-joined-away.md`, with the bound.
