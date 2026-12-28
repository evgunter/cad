---
id: a-frame-carried-along-a-curve-rolls-by-how-many-places-are-asked
kind: issue
title: A frame carried along a curve is rolled by the steps between the places asked for, so another count of places gives another roll at the same place
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by the unit that closed
`a-fitted-sweep-strays-from-its-path-and-says-nothing`, whose *Done when*
asked for it (LATHE, 2026-12-28).

## What

`sweep_places` (`crates/sweep/src/skin.rs`, `PathCarry::of`) carries a start
frame along a path by one double reflection from each place to the next. The
rule is parallel transport (`crates/sweep/README.md` `[sweep.frame]`), and the
step approximates it, fourth order in the spacing. So the roll at one place
depends on how many places were asked for. On the tour's twisted cubic 6
places end 0.097° off parallel transport, and 17 end 0.001° off (a replica of
the algorithm, not the kernel). On a planar path the step is exact.

Its callers are lofts, which take the frames they are given, so no body is
wrong by its own words. What is untrue is the frame. So P2 and not P1: the
effect is measured and small, and nobody is known to need it yet.

## What it takes

The roll is chosen at `f64` and claimed nowhere
(`RigidMotion::least_turn_selected`), so nothing has to be certified, and the
lanes' half (`PathCarry::minted`) stays as it is. The carry would step along
the path's own spans, each cut finer until the roll settles, and each place
would take its reference from the step before it. What makes that more than a
small change is what the steps decide:

- **the fold-back and the coincident stations.** Both are read between the
  places asked for, name them, and are cured by asking for more
  (`SkinError::PathFoldsBack`, `SkinError::PathStationsCoincide`). Between
  finer steps a smooth path never folds back and two places at one point are
  no fault, so both refusals would be left for a corner of the path, and
  their words, recourses and Python tags would change. `[sweep.frame]` says
  what a step refuses, and would say it again;
- **where the tangent vanishes between two places**, which nobody reads
  today;
- **when to stop cutting.** A roll wrong by δ moves a section's point by δ
  times its reach, which the carry is not told;
- the rows that pin the step: `the_carry_is_wangs_double_reflection_on_a_helix`,
  `a_half_turn_between_two_stations_refuses_and_more_stations_carry_it`,
  `the_station_step_owes_no_conditioning_and_builds_inside_its_old_band`,
  `each_path_decision_has_an_in_band_twin`
  (`crates/sweep/tests/review_m5_pr10.rs`), and
  `two_stations_that_coincide_refuse_at_the_carry`
  (`crates/sweep/tests/one_door_for_coincident_sections.rs`).

`a-sweep-along-a-free-curve-has-no-certified-wall` needs the same frame,
certified, and `work/onehome/a-path-held-at-a-lane-scalar-owes-a-roll-that-follows-it.md`
the same frame where the path moves with the variables.

## Done when

A place's frame is the path's own there, to the rounding of its arithmetic
and at most ε over a section's reach, however many places are asked for with
it.
