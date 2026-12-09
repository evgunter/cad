---
id: a-donut-less-a-rod-and-their-meet-miss-the-donuts-volume-at-one-fuzz-seed
kind: issue
title: A donut less a rod and their intersection do not add up to the donut's volume at fuzz seed 0x5759ba63eb5bbbcd, ε 1e-6
status: open
opened: 2026-12-07
priority: P1
cost: M
---


Found by HELDRECORDS' `heldrecords/split-records` measurement (hosted
`probe.yml`, sweep, slow set on, ε 1e-6, 2026-12-07), as a verdict that
moved between two runs only because the fuzz draws a new seed each run.

## What

`crates/sweep/tests/germ_torus_rods.rs`
`random_rods_through_the_tube_never_answer_a_wrong_body` fails at

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x5759ba63eb5bbbcd CAD_FUZZ_EFFORT=1

on rod 15 (`p (0.04544845412948217, 0.01363928157030665, -1.7202131141998964)`,
`d (0.2143446857506935, -0.9762181402523347, -0.032473040090351006)`,
`w 0.021953447735319064`), with the identity
`vol(A ∖ B) + vol(A ∩ B) = vol(A)` missed by more than `1e-8 · vol(A)`.
Both volumes were met, so the fuzz held the pair to the identity.

Reproduced locally on main at `c6519ad01` and on the branch's head alike
(the failure text is identical; the branch changes only the split, which
no Boolean enters). Not measured: which of the two bodies is off, and by
how much.

## Owed

Read the two bodies at that rod against an independent volume (the
donut is a solid of revolution, the rod a prism): a wrong body is a
refusal owed; a right body measured wrong is the volume lane's. Pin the
seed as a deterministic row beside the fix (discipline §8).
