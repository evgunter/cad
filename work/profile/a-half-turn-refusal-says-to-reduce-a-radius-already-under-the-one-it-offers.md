---
id: a-half-turn-refusal-says-to-reduce-a-radius-already-under-the-one-it-offers
kind: issue
title: A half-turn refusal says to reduce a radius that is already under the one it offers
status: open
priority: P3
cost: E
opened: 2026-12-26
---

At ε = 1.37e-12, a chain in mm: `at (0, 0)`, `line_to (20, 0)`,
`line_to (30, 10)`, `toward (0, 1)`, then a corner of radius 0.7 onto an arc
about (12, 16), clockwise, to the start. It refuses with:

> no corner of these carriers takes a radius-0.0007 m fillet; at corner
> (0.03, 0.0247177979): the fillet turns so nearly a half turn that its legs
> do not place it; the largest radius that fits is 0.0009999999999 m.
> Recourse: reduce the radius

The refusal is right: `|u₁ + u₂|` is 0.249, and twice the session box over
the rounding reach (3,471 m) is 0.576. The recourse is not. The radius asked
for is already under the one that is offered, and reducing it does not help:
at 0.354 mm the chord is 0.363, and as the radius goes to nothing it stays
under 0.45. Going up to 1 mm, where the offset curves touch, is what builds.

The sentence is written by `CornerReason::NearHalfTurn`'s arm in
`crates/profile/src/path.rs`, which calls the touching radius
`HalfTurnRadius::LargestThatFits`, and the envelope adds "reduce the radius"
whichever side of it the asked one is on. A half-turn refusal whose touching
radius is above the asked one should say to raise it to that.
