---
id: the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself
kind: issue
title: The tour's six-turn spring, one swept NURBS wall, spends the gate's pair budget against itself: Budget(Pairs) on the wall's self-pair in 39 to 50 s
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

Measured 2026-12-09 by `budget-refusals-on-valid-bodies-at-the-merged-gate`'s
re-measure (probe run 48496956436, branch
`embedwalk/budget-remeasure-m-tour`): main `47fbdfc848` with a
log-and-pass hook in `AtRestBody::validate` that asks
`clearance::embedded` over each solid at the gate's budgets (depth 40,
65,536 pairs). The hook's commits are on
`embedwalk/budget-remeasure-instrument`, not for merge.

The tour's `projectbox` spring (`demos/tour/src/projectbox.rs`,
`spring`, `standing_spring`) is a six-face solid whose coil is one swept
NURBS wall. Every ask of it refuses
`Budget { stop: Pairs { max_cell_pairs: 65536 }, a: 5v1, b: 5v1 }`: the
wall against itself.

| test (`demo-tour::all`) | asks | seconds per ask |
|---|---:|---:|
| `projectbox::tests::the_bored_box_its_halves_and_the_spring_pass_their_tiers_and_the_above_half_is_three_solids` | 2 | 49.8, 38.8 |
| `projectbox::tests::the_round_coils_own_quadrature_is_the_pinned_oracle` | 1 | 47.0 |

On 2026-12-06 (`embedgate/gate`, the tour walk) the round-wire spring
refused the same way, `Budget(Pairs)` Nurbs/Nurbs in about 33 s per ask.
Nothing since has moved it. With the gate refusing, the tour's
`projectbox` section stops at the spring.

Not traced past the refusal. The open question is which pairs fill the
budget. Candidates are the cells of adjacent turns, which stand one wire
pitch apart, and cells along the wall's own seam, where it meets itself.
The next step is a trace at the walk's `Budget` site, giving the
refusing level's open pairs, their depths and their separation
enclosures.
