---
id: two-tubes-a-micrometre-apart-in-radius-are-marched-for-minutes
kind: issue
title: A file whose pipe walls differ by a micrometre in radius across their joint keeps the pair section's march running for minutes before it answers
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by the lane that made a pipe's bend re-import (branch
`importgate/pipe-bends`).

## What

A STEP file of a pipe that bends round 0.9 rad on a ring of 1.5 m and runs
on straight for 0.4 m, tube radius 0.25 m, whose straight wall is stated
1e-6 m wider than the bend's (1000 ε at 1e-9). The joint's edge stands on no
section of the two within the file's uncertainty, so the import should
refuse. In a debug build it had not answered after 7 min of
CPU time. Two bends whose tubes differ by 1e-6 m do the same. At 3e-8 m
(30 ε) the first refuses after 10 s and the second after 3 s, on limb 3's
uniqueness tube. No optimised build was timed.

A stack taken at 7 min stands in `ssi::exhaust::sweep_r3` (called by
`account_r3`, `implicit_pair_r3`, `march_cylinder_torus`,
`PairSection::carry`, and `served_pair` in
`crates/step-import/src/build.rs`). An earlier one, before 100 s, stood in
`ssi::certify::probe_tube_analytic`.

## What would close it

The march answers or refuses such a pair at a bounded cost, as the plane ×
NURBS lane's near-tangent poses do, or the pose is refused as near tangent
before it is marched.
