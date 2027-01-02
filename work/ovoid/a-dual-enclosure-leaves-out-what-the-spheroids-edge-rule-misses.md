---
id: a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses
kind: issue
title: A DualInterval's enclosure of a spheroid face's rates leaves out what its edge rule misses
status: open
opened: 2027-01-02
priority: P3
cost: M
---

A dual reads the rates of a spheroid face, and the area of one with an edge
aslant, by eight Gauss nodes on each panel of an edge
(`crates/geom-brep/src/props/curved/spheroid/rule.rs`). At `DualInterval`
each is an enclosure of the rule's rounding, and what the rule itself misses
is in none. It is a truncation and no rounding.

**How small it is at a point.** Eight nodes miss at most `2.5e-19` of the
most that the integrand, or its rate, is on the ellipse that a panel is clear
of a branch point by. That most is not bounded by proof. Sampled over 477
panels, it is 28 of the largest element times the panel's turn, for an edge
that moves by the radius. Measured against 40 nodes at 50 digits, over ratios
from 1e-4 to 1e4, a rate is off by 2e-19 at most and a value by 2e-21, where
the rounding is 1e-16. That is why this is P3 though a design page discloses
it: the effect was measured and is small.

**Over a box** the panels are chosen at its middle (`Branches::clear`). On 40
faces, one number at a time, none of 586 enclosures at a half width of 1e-13
and of 428 at 1e-11 missed the truth at four places in each. Wider ones are
hardly read: nine at 1e-9 and none at 1e-7, the loop not shown closed.

**The rule's work is charged to no budget.** An edge takes up to some 1,000
panels of eight nodes, where the certified quadrature charges each of its own.
A span that is no number would never read as clear, and would be halved to
`2^48` panels. The decisions before the rule refuse such a face, and nobody has
reached it.

**Why it is not charged.**

- A bound on the integrand's most over the ellipse, for a circle that the
  tangent moves any way, has to follow `W` past the sphere's real points and
  through the two poles of `1/(1 − s²)` that it cancels. A crude one, by
  Cauchy's estimate in the parameter, loses a factor `κ`.
- `Real::left_out` carries a remainder's rate where the caller bounds it in
  each number that it rests on (`RestsOn`). What is missing here is that
  bound: the rule's miss is charged nowhere, in a value or in a rate.

Nothing reads such an enclosure as certain today (ERROR-DESIGN E4).

**True when done.** An enclosure of a spheroid face's rate, and of its area at
a dual, holds the truth by proof, over a box too.
