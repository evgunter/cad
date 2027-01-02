---
id: a-converged-face-takes-most-of-a-measurements-budget
kind: issue
title: A face with nothing left to gain takes most of a measurement's budget, and the face that is wide stops a round short
status: closed
closed: 2027-01-02
branch: quad/area-refines
opened: 2026-12-26
priority: P1
cost: M
---

## Seen (QUAD, 2026-12-26, main `1280cbc3904`)

The twisted loft of `crates/sweep/tests/a_rod_through_a_lofted_wall.rs` in
common with a ball of radius 0.2 whose centre is on the wall at mid-height:
a cap of the sphere and a trimmed disc of the wall. The centre stands `y`
along the wall from the wall's middle. Asked the suites' resolution within
their budget at ε = 1e-9, 26 centres from `y` = -0.25 to 0.125, 0.015 apart:

| ball's pole | meets | stops at `Wall` |
|---|---|---|
| along `x` | 26 | 0 |
| along `z` | 23 | 3 (`y` = -0.04, 0.035, 0.05), wall half-width 1.47e-6 to 1.53e-6 |

Each of the three meets within twice the budget. So whether a shape meets a
resolution hangs on how the ball's seam lies.

## Why

The walk's own ledger at `y` = -0.04. The budget is 64.5 million; each entry
is the round a face goes to, what that costs, and the width it removes.

| spent before | sphere's cap | wall |
|---|---|---|
| 15.2 M | round 6: 12.9 M for 1.2e-11 | round 6: 2.2 M for 3.8e-5 |
| 30.3 M | round 7: 25.8 M for 3.9e-13 | round 7: 4.4 M for 1.1e-5 |
| 60.5 M | | round 8: 8.8 M for 2.9e-6, does not fit |

The cap takes about 51 million of the budget. With the pole along `x`, where
the cap is at its floor at round 0 and leaves the walk, the wall reaches
round 8 and the whole measurement spends 18 million.

A step takes its units widest first, and goes on down the ranks until it
holds as much work as the question has spent
(`geom_brep::props::quad::batch_end`). The wall's next round is less than
that, so the step takes the cap's as well, whatever it buys. The rule wants
steps that double, so that their number is logarithmic in the budget. It
does not ask whether a rank is worth its cost.

Where the shell's reference stands is not the cause: at one round the wall's
width about the ball's centre is 7 to 9 % less than about the reference that
main takes, and the wall is short by a whole round, a factor of four.

## Owed

A step that leaves out a unit whose next round buys next to nothing beside
what the step's first ones buy, or beside the width asked, and still takes
few steps. The rule must go on depending on yields and costs alone, never on
the order of the faces or how the surface is cut (`[tolerance.measure]`).
The measure is the three poses above within the suites' budget, and
`crates/topo/tests/a_conic_torus_whole_and_as_tiles_spend_alike.rs`.
`the-one-cell-lanes-spend-by-how-their-surface-is-cut` is another cause of
uneven spending: the cost of a round by the number of trim edges.

## Closed (2027-01-02, `quad/area-refines`)

A step takes whole ranks down to an eighth of the best yield and no further
(`geom_brep::props::quad::batch_end`), and nothing that was spent enters it. So
the cap, whose next round buys next to nothing, is left where it is.

The three poses, asked the suites' resolution within their budget at ε 1e-9,
work past the reading:

| `y` | pole | main of 2027-01-02 | this branch |
|---|---|---|---|
| -0.04 | `x` / `z` | met, 18.6 M / 25.1 M | met, 17.6 M / 18.4 M |
| 0.035 | `x` / `z` | met, 18.6 M / 25.3 M | met, 17.6 M / 18.4 M |
| 0.05 | `x` / `z` | met, 18.6 M / 24.7 M | met, 17.6 M / 18.3 M |

Main met all three before this, for a cause that was not looked for. What the
ball's pole costs is gone with the rule. Row:
`a_batch_reaches_a_fixed_share_under_the_best`
(`crates/geom-brep/src/props/quad/run.rs`).
