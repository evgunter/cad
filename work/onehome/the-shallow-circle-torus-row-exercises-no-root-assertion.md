---
id: the-shallow-circle-torus-row-exercises-no-root-assertion
kind: issue
title: a_shallow_crossings_root_is_within_the_band_or_refused: the door refuses every pinned pose, so its root assertions never run
status: closed
opened: 2026-11-21
closed: 2026-12-26
priority: P3
cost: E
---


## What

`crates/geom-brep/src/curve_face/circle_torus.rs:2058` `a_shallow_crossings_root_is_within_the_band_or_refused` judges the circle × torus door on the three `SHALLOW_POSES`. On both lanes and every ε the door refuses each pose, so the row's root assertions (every true root held, each certified root within `Kε` of arc of one) never run. It passes vacuously on that half. Add a pose the door certifies, or a counter that requires one certified answer.

Filed from the second delta review of PR 7131.

- 2026-12-24 (tracker clean-up): P3, from P2: an assertion that never runs is a guard, which does not inherit the band of what it guards.

## Closed 2026-12-26 (ONEROUND, `oneround/conic-root-slacks`)

The door places every crossing of the three poses on both lanes, and the row
(`a_shallow_crossings_root_is_answered_within_the_band`, renamed) is red on
any refusal, so its root assertions run on each.
