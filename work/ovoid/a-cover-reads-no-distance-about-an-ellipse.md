---
id: a-cover-reads-no-distance-about-an-ellipse
kind: issue
title: A cover reads its distance about a line, a point and a circle, and none about an ellipse, so an arc beside an ellipse it nearly touches off that ellipse's span can still escalate
status: open
opened: 2026-12-24
---

## What

`Cover::range_about` takes an `Around` (`crates/geom/src/cover.rs`): a
line, a point or a circle. The curve pair's pose reads it to prove two
spans apart before it escalates on their whole curves
(`EdgePairPose::SpanClear`, `crates/geom-brep/src/curve_pair/pose.rs`,
"Two spans apart"). Where a side is an ellipse, that side gives no
`Around` (`about` in the same file), so the pose has only the range of
the ellipse's own span about the other curve, and the two spans' parting
along a direction.

Those are not enough for an arc that lies inside the other's hull. The
pair then escalates as it did before, on the ellipse arm's row
(`EdgePairPose::CoplanarSubSide`). It never answers wrongly.

**The witness**, at ε = 10⁻⁹ and K = 10, in `z = 0`: the unit circle
about the origin over `(3, 7)`, and the ellipse of semi-axes `0.5` along
`x` and `0.3` along `y` about `(0, 0.7 − 5.5·10⁻⁹)` over `(2, 5)`. The
curves come within the band's gap at `(0, 1)`, which neither span holds.
The spans are about 0.66 m apart, and the pair escalates.

## How often

Measured with a scratch probe on `ovoid/spans-apart`: 1,500 random pairs
of each two kinds, each pair near touching at a clearance between
1.5·10⁻⁹ and 9.5·10⁻⁹, with random spans. These are the pairs whose spans
stand 3 cm or more apart, and how many still refuse:

| pair | in one plane | tilted by up to 10⁻⁷ rad |
|---|---|---|
| line with circle, line with ellipse, circle with circle | 0 | 0 |
| circle with ellipse | 87 of 973 | 17 of 973 |
| ellipse with ellipse | 135 of 941 | 25 of 941 |

Before the stage, nearly all of the pairs in one plane refused.

## Whether a plain profile reaches it

Not with its dimensions as designed. Probed at the default band: a 2:1
vessel head (semi-axes 1 and 0.5) with a circle of radius 0.5 or an
ellipse of 0.9 by 0.5 inside it, touching at the pole, and a bud's
meridian (an ellipse of 0.3 by 0.8 joined at its equator to a circle of
radius 0.3). Exact, each pair of spans off the touch reads no meeting,
and the bud's joint reads its one meeting.

**It takes two dimensions that differ by 1 to 10 nm where the curves
nearly touch**, for example one of them written out to 8 or 9 decimals.
Then the head's arc over `(0, 1.2)` beside the inner *ellipse's* arc over
`(0, 1.2)`, both ending short of the pole, escalates on `CoplanarSubSide`.
Beside the inner *circle* it does not, and neither does an arc on the far
side of either.

## The shape to give

An `Around::Ellipse`, read by every kind of piece. A lower bound on one
point's distance from an ellipse exists (`Ellipse::distance_below`), and
its gauge (`EllipseGauge`). What is missing is the bound over an arc of
points. The ovoid's profile pairs are where it would matter first, since
an ellipse arc there is read against its neighbours' lines and arcs.
