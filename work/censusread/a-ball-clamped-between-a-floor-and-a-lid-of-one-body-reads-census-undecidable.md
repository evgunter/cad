---
id: a-ball-clamped-between-a-floor-and-a-lid-of-one-body-reads-census-undecidable
kind: issue
title: A ball clamped between the floor and the lid of one body, touching at both poles, unions to two solids and its census reads CensusUndecidable MayOverlap
status: open
opened: 2026-11-30
priority: P2
cost: M
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported]
---

Found by the review of PR 7905 (branch `tang/ball-on-brick-pole`) and filed by its implementer from the reviewer's measurement; not re-measured by the filer.

## Measured (the reviewer's)

A ball clamped between the floor and the lid of ONE body, touching it at both of its poles. The union builds two solids at the right volume (68.1888 with the lid), each touch carrying its record, and `validate_pseudomanifold` over the result's own records answers `CensusUndecidable { reason: MayOverlap }`, at ε default, 1e-6 and 1e-12.

A ball touching the body at one pole, on its floor alone, passes tier 3′ on the pole's vertex–face record (`crates/sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`, `a_ball_on_a_brick_at_its_pole_builds_its_closed_forms`).

## Not known

Which reading answers `MayOverlap`: the cross-solid lane on a curved face within reach of a second face of the same partner solid (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md` is the neighbouring limit), or the second record's confirm. The boolean's side is settled: both touches are decided and recorded by `boolean/point_touch.rs`.

## What a fix owes

The pose pinned at its finding first, then the census reading two recorded point touches of one ball on one partner solid as the two touches they are.
