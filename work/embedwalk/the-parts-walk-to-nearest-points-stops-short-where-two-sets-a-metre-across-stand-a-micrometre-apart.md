---
id: the-parts-walk-to-nearest-points-stops-short-where-two-sets-a-metre-across-stand-a-micrometre-apart
kind: issue
title: The parts' walk to two sets' nearest points stops short, where the sets are a metre across and stand a micrometre apart
status: open
opened: 2027-01-02
priority: P3
cost: M
---


`clearance::nearest_apart` (`crates/topo/src/clearance.rs`) stops its walk where a step brings
the vector no nearer, read by comparing two squared lengths (`nearest_points::Step::Nearer`).
Where the corners stand a metre off and the sets a micrometre apart, a step that would turn
the direction by a milliradian shortens the vector by some 5e-12 of itself. Rounding hides
that, the walk ends, and the direction it ends on can read no gap.

**Measured on the other reader of the walk**, `separating::between`, which had the same stop
(PR 12499). Two quarter-metre walls crossed square, a micrometre apart, turned 300 ways: the
direction found parted 179 of them, and all 300 once the walk went by which corners bear the
nearest point (`Step::Borne`). On poses drawn at random the two rules lost alike.

**Not measured here.** `nearest_apart` also ends by a share of the distance (`NEAREST_SHARE`),
its points are a net's and a piece's, and its cuts are made by the vector it ends on, so its
answers would move. What is lost is cuts, and a gap read short: never a wrong answer.
