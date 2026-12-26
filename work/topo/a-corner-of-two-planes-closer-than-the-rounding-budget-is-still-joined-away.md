---
id: a-corner-of-two-planes-closer-than-the-rounding-budget-is-still-joined-away
kind: issue
title: At the least tolerances, a corner between two planes that part there by less than the run's rounding budget is still joined away, and tier 3 passes the body
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner, 11488]
---

What PR 11488 leaves of the first row in `refs`. Measured by its lane, 2026-12-26.

**What is left.** The join keeps a corner between two planes that barely part only where a vertex of the two edges is shown to stand off the line that the planes meet in (`geom_brep::off_the_planes_line`). That reading trusts a vertex's distances from the two planes no further than the run's rounding budget for the lengths that it reads, which is geom-core's README, "Re-posing, never charging". So where every vertex is nearer to both planes than about 36 unit roundoffs of the longest length, the corner is not shown, and the join takes it, as it did before.

- **At eps 1.37e-12**, about the least that a run admits, that is 0.3 eps at a length of 100. A slab 200 long, its top leaning 0.3 eps per unit, against a floor whose outline is (0.3, 0), (0, 0.5), (0.3, 1): 10 vertices for 11, tier 3 green. Five more outlines within 0.6 of the planes' line lose their corners the same way. With a slab of 50, and with an outline that starts at x = 1, no pose tried does.
- **At eps 1e-9** the same length gives 4e-4 eps, and at 1e-6 it gives 4e-7 eps. No pose tried at either loses a corner.

**Why it is not simply a tighter reading.** A vertex cut where two shallow planes cross stands off them by rounding alone. Over 220 poses at each eps, where one line is cut in halves and in thirds, the most that rounding gave was 1.4 eps of the 10 that would show a corner. So the reading has room, and none that a site may take: that README lets no site hold a bound of its own.

**The solid is within eps of the right one**, as in the first row in `refs`. What is wrong is the outline of two faces.

P2, below that row: it needs a run near the least tolerance, and two faces nearer to each other than a part of that.
