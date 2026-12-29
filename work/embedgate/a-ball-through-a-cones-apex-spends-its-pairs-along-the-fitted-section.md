---
id: a-ball-through-a-cones-apex-spends-its-pairs-along-the-fitted-section
kind: issue
title: A ball or cone cut through a cone's apex spends its pairs beside the fitted section there, or refuses at once
status: open
opened: 2026-12-29
priority: P1
cost: H
---

## Finding

The bodies of
`a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order`
and of its twin about a moved cone, asked for their embedding at 1e-9, on main at
`8e8afd57a5` with PR 12098 and PR 10686. Neither the section ellipse nor PR 12045's
reading of the apex frees one. The pair is always the ball and the cone's wall, beside
the section that the two share, a fitted spline whose two ends leave the apex along two
rulings.

- **At 65,536 pairs, one body asked:** all spent, in 724 s. The splits gather within
  3e-4 of the apex.
- **At 3,000 pairs, seventeen refused:** thirteen by the budget, at cells up to 0.2 from
  the apex, and four at `Departure` with no depth spent.

Not traced further. The third test, a rod or a cone through the apex, was not asked.

## Close when

The bodies of the three tests are embedded within the budget, or a row says why one is
not.
