---
id: a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit
kind: issue
title: a cone face's row grading turns on a quarter-turn window read to its last bit
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Found by a designer weighing `the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn` (2026-12-07), read in the tree and not run.

## What

`trimmed::reach_graded` returns a cone face's lattice rows ungraded where `span <= FRAC_PI_2`, and grades every gap otherwise. A quarter turn is a window bodies have, and no read of a window is exact on every body (the unit above has the measurements: 1 ulp on a boolean's rim, 5 on a fillet slit). So a cone face a quarter turn round whose window reads π/2 + 1 ulp is graded and its twin that reads π/2 is not: two builds of one geometry lay different rows, by the last bit. The function's own row runs at exact windows (`for span in [1.0, FRAC_PI_2, PI, 1.5 * PI, TAU]`).

`[mesh.sizing]` says a constant that a window is compared with sits off the round fractions of a turn. This is the one that does not.

## What closing it takes

A threshold between a quarter and a half turn that is no round fraction, which is a measured choice like `GAP_TURNS` beside it: that constant's doc records the needle funnels a quarter turn and one radian round as folding nowhere ungraded (504 cells), and nothing between a quarter and a half turn. So the funnel measurement is redone at the candidate threshold before it moves, and the row runs windows a rounding either side of a quarter turn.

**Evidence from the angular cap's review (2026-12-07, PR 8686).** The README's new `[mesh.sizing]` sentence, that a constant a window is compared with sits off the round fractions of a turn, is contradicted by `trimmed::reach_graded`'s `span <= FRAC_PI_2` (crates/mesh/src/trimmed.rs, `reach_graded`); the cap's unit leaves it, as ruled, and this row is where it is answered.
