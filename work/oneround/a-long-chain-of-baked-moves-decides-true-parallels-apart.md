---
id: a-long-chain-of-baked-moves-decides-true-parallels-apart
kind: issue
title: a long chain of baked general moves decides true parallels apart at the least admitted ε over the whole box
status: open
opened: 2026-12-11
priority: P3
cost: M
refs: [8299]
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
