---
id: a-mirrored-ball-on-the-moved-cones-apex-mints-an-edge-whose-tube-probe-is-silent-at-1e-12
kind: issue
title: A ball mirrored through the moved cone's apex mints a section edge whose rung-3 tube probe is silent at every rung at ε 1e-12, so the join refuses its description with the cone first
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Filed by `sectcone/apex-arc-chart` (PR 9745), 2026-12-22, from its hosted probe at ε 1e-12 (run 50932395051).

## What

`sweep` `a_cone_with_a_ball_or_a_cone_in_every_order.rs`, `a_ball_through_the_moved_cones_apex_builds_in_every_order`: the ball of radius `0.4` within one face, its centre mirrored through the apex (`ball_on_the_apex(moved(), −(1, 0.3, 0.5))`), `K` moved off every axis. At ε 1e-12, with the cone first, ∪ ∩ ∖ each refuse

`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: AnalyticRung3(Tube(ProbeSilent { rungs: 20, refused: 20 })) })))`

and the ball-first order builds all three. At the default ε and at 1e-6 all six build (runs 50932378830, 50932386287), as do the other seven balls through the apex at 1e-12. The refusal is the join's: the minted section edge's analytic rung-3 certificate finds no tube at any of its 20 rungs, before any pcurve of the result is minted, so the cone chart's apex end (PR 9745) is not reached. The row pins it there (`TUBE_SILENT`, `apex_pins`).

Measured on main's reading (PR 9745's review, 2026-12-22, probe branch `sectcone/review-9745-r1`, run 50986395220): with the cone's stated apex ends switched off (`reads_singular_ends` answering no spline on a cone, as on main), the same pose with the cone first refuses the identical `TUBE_SILENT` in all three ops at ε 1e-12. The wall is the join's own and does not depend on the apex image. Not measured: which edge of the section it is (the arc through the apex or another), and its tube's margins.

## Done when

The pose's six runs build at ε 1e-12, or refuse past the join with a different named refusal; `apex_pins` loses its case.

## The row's time at the least ε (GREEN lane B, round 13)

`a_ball_through_the_moved_cones_apex_builds_in_every_order` passed at the least ε in the 12-27 nightly and ran out of the nightly's 1800 s in the 12-28 one (run 52231440220, at `2d867c8eb8`). Run locally at the least ε, it took 2456 s at `654cfd53fa` (12-27), 2646 s at `2d867c8eb8`, 1524 s at LATHE's PR 10976 (`97ff94cf10c`) and 761 s on main `97d835719df`, and passed each time. So it sat near the nightly's limit and no merge slowed it; it is held here, as a timeout is, until a nightly shows it inside the limit.
