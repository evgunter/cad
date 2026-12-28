---
id: a-leaned-arc-of-a-hundred-metres-refuses-at-the-least-tolerance-where-an-upright-one-builds
kind: issue
title: At the least tolerance an arc of radius past 110 m extrudes upright and refuses leaned: no offset bound, or a volume that is not computed
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by PR 10812's review, which let an arc extrude along any vector.

At ε 1.37e-12, the least a run may ask for, an oval of quarter turns whose
radii are 300 m and 75 m builds along `(0, 0, 1)` and refuses along
`(0.5, 0.3, 1)`: `DescriptionUncertified` under
`AnalyticRung3(NoOffsetBound { operand: EllipticCylinder })`. The review met
it from a radius of about 110 m, and `VolumeUncomputable` beside it. An
obround of radius 75 m builds both ways, and at ε 1e-9 so does the oval.

The rounding of a coordinate of a hundred metres is 1.4e-14, a hundredth of
that ε, and an elliptic wall spends more of it than a circular one. It is
outside the sizes and tolerances that documents use, and typed.

## Done when

The oval above builds along `(0.5, 0.3, 1)` at ε 1.37e-12, or the session's
box says that a body of that size is past what the least tolerance serves.
