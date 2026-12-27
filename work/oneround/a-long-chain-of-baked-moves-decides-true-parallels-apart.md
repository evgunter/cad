---
id: a-long-chain-of-baked-moves-decides-true-parallels-apart
kind: issue
title: a long chain of baked general moves decides true parallels apart at the least admitted ε over the whole box
status: open
opened: 2026-12-11
priority: P3
cost: M
refs: [8299, 9965]
---


Measured by a designer of the rigid-motion fork on the crate
(`origin/main` at `4b3825279a`;
`analysis/design-fork/what-makes-twelve-numbers-a-rigid-motion/round-5/C.md`),
with `geom_brep::directions_parallel(Directions::Axes, a, b,
Lever::unsourced(arm), Band::new(ε, 10ε))` on 500 sets of a cap, a
cylinder and a flat wall built on one axis, each moved by fresh general
turns re-squared at every move.

At the least admitted ε (1.97e-13 m) with the whole 1 km box as the
arm, true parallels are decided APART after long chains under either
re-squaring rule weighed: from about 1,500 moves under the polar step
(442 of 500 cap and cylinder pairs at 10,000 moves), from about 250 for
a direction held outside the `w` slot under squaring about `w`. One
body's origins drift the same way (a second origin a median 1.1e-13 m
off the shared axis line after 10 moves). At ε = 1e-9 every pair reads
parallel at every arm out to 10,000 moves.

The admission rule budgets a short chain (`SHORT_CHAIN_ULPS`); nothing
bounds how many times a body's stored frames are moved and re-rounded.
Not checked: how often production bakes a general move into a body, as
against holding it as a placement (`Framed`'s map), and whether any
workflow reaches hundreds of baked moves. Banded P3: a wrong decision
that needs a long chain at the smallest admitted tolerance over the
largest arm.

## One motion repeated refuses its own lines (2026-12-26)

A line's direction is a unit vector after every move and its span never
changes (`crates/geom-core/README.md`, "A stored direction"), while its
vertices take the few roundings by which the motion's matrix is off a
rotation. A chain of drawn motions averages those out. One motion
repeated adds them up, and the line's end leaves its vertex.

Measured by the review of `oneround/stored-direction`: bricks 3 m × 2 m
by the length given, each turned by one drawn rotation again and again,
30 rotations. "Before" rescaled a line's span by the length that its
direction's image was divided by, so the line took the stretch too.

| ε (m) | Brick | Moves | Worst end off its vertex, before / with the rule (m) | Valid of 30, before / with |
|---|---|---|---|---|
| 1.37e-12 | 200 m | 300 | 7.6e-13 / 3.2e-12 | 30 / 16 |
| 1.37e-12 | 600 m | 100 | 1.2e-12 / 6.3e-12 | 29 / 7 |
| 1.37e-12 | 1000 m | 30 | 1.0e-12 / 1.9e-12 | 30 / 20 |
| 1.37e-12 | 1000 m | 100 | 1.9e-12 / 6.3e-12 | 19 / 2 |
| 1.37e-12 | cube, 1132 m | 30 | 1.4e-12 / 2.7e-12 | 28 / 19 |
| 1e-11 | 600 m | 300 | 2.0e-12 / 1.8e-11 | 30 / 25 |
| 1e-11 | 1000 m | 300 | 2.9e-12 / 1.9e-11 | 30 / 18 |
| 1e-11 | cube, 1132 m | 300 | 5.0e-12 / 3.2e-11 | 30 / 21 |

At ε = 1e-9 and 1e-6 no verdict moves: six bricks in five rotations each
are valid after 10,000 moves, their worst end 5.2e-10 m off. A finished 1 km
beam with a notch cut out of it, turned at the least ε, still finishes in
13 of 20 poses after 30 moves (20 before) and in 0 after 100 (11 before).

A wrong refusal, never a wrong answer, and only from a long chain of one
motion near the least ε. A row holds the drift to the moves times the
length times half an ulp; the worst it reads is two thirds of that
(`a_brick_moved_by_one_motion_many_times_keeps_its_ends`).
