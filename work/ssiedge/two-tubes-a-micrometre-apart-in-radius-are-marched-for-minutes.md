---
id: two-tubes-a-micrometre-apart-in-radius-are-marched-for-minutes
kind: issue
title: A file whose pipe walls differ by a micrometre in radius across their joint keeps the pair section's march running for ten minutes (debug) before it refuses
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
refuse. In a debug build it does, after 596 s: "the exhaustiveness
subdivision exceeded its 200000-cell budget". Two bends whose tubes differ
by 1e-6 m had not answered after 100 s, and were not waited out. At 3e-8 m
(30 ε) the first refuses after 10 s and the second after 3 s, on limb 3's
uniqueness tube. No optimised build was timed.

A stack taken at 7 min stands in `ssi::exhaust::sweep_r3` (called by
`account_r3`, `implicit_pair_r3`, `march_cylinder_torus`,
`PairSection::carry`, and `served_pair` in
`crates/step-import/src/build.rs`). An earlier one, before 100 s, stood in
`ssi::certify::probe_tube_analytic`.

A cone does the same (2026-12-24, `importgate/tapered-bends`): a taper of
half-angle 0.2 rad running into a bend, its cone stated 1e-6 m wide of the
bend's tube at the joint, refuses after 46 s in a debug build on the same
200000-cell budget. Where the two agree the import takes the circle and
marches nothing, and where they are undecided it refuses before the march.

## What would close it

The march answers or refuses such a pair at a cost an import can pay, as the plane ×
NURBS lane's near-tangent poses do, or the pose is refused as near tangent
before it is marched.
