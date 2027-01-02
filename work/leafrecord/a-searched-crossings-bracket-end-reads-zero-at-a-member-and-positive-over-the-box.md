---
id: a-searched-crossings-bracket-end-reads-zero-at-a-member-and-positive-over-the-box
kind: issue
title: A searched crossing's bracket end reads zero at a member and positive over the box
status: open
opened: 2027-01-02
priority: P2
cost: E
---


`StoredRootRead::ConicBracket` (`crates/geom-brep/src/certify.rs`, the `Door::ConicQuadric |
Door::ConicTorus` arm) reads the residual's sign at the two ends of a bisected crossing's bracket,
with no band (`Closing::Proved`). Over a box an end's residual is an interval on one side. At a
member the bisection runs until the bracket is as narrow as `f64` allows, and the residual there can
round to exactly zero. The answer is the same crossing. The record is not.

**The pose.** A circle of radius 1 in `z = 0`, and a cylinder of radius 0.3 about an axis along
`(0, 0.6, 0.8)` through `(1.3 - 3e-7, 0, 0)`, turned about `z` by −5.689e-4
(1.3 times the angle −4.376e-4 that the corner stood at), ε = 1e-9, over a box of ±1e-8 in that angle. The crossing is read by
`offset_derive::round_edges_crossing`.

| | ends of the bracket | the crossing, against the turn |
|---|---|---|
| the box | Negative, Positive | not past it |
| the member at −1e-8 | Negative, Zero | not past it |

The same at each of the three poses whose records were printed; the other 115 to 121 readings
of each agree. Of 24 poses 16 were answered over the box, and a member's record differed at all 16.
At ε = 1e-6 the box answered none, and at 1.37e-12 it left all 16 that it reached open.

**What hides it.** No body reaches it over a box today. A moved corner is asked of the Newton first,
and `kept_root` refuses there before it searches
(`work/boxwidth/a-moved-corner-on-a-round-wall-is-never-found-over-a-box.md`). Any reader that
stores a searched crossing over a box has the same reading, so look at those first: the crossings
that a Boolean cuts on a round edge go through the same door.

**Owed.** A reading at a bracket's ends that is the crossing's own: a zero beside a side is a bracket
too (the crossing is at that end), so "the ends are on two sides" can be one verdict in place of two.
A row over a box with whole records goes in with it.
