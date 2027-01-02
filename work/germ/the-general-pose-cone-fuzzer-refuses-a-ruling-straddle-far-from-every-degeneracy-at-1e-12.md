---
id: the-general-pose-cone-fuzzer-refuses-a-ruling-straddle-far-from-every-degeneracy-at-1e-12
kind: issue
title: section_cert's general-pose cone fuzz row fails on three seeds, one a ruling_discriminant_straddle refusal 0.48 m off every degeneracy at 1e-12 and two untraced
status: open
opened: 2026-12-07
priority: P2
cost: M
---


Found by lane `heldrecords/crossings-one-key` (PR 8734) on its base
measurement: hosted probe run 47897956456
(`heldrecords/crossings-one-key-base-te-1e-12`, main `8eb91f270`,
`CAD_TOLERANCE_EPS=1e-12`). The head run, on a different seed, passed. PR
8734 touches no section code.

## What

`boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/cone_pair_search.rs`) reported one
mismatch:

> cone near an apex: cone apex (342.15, 324.16, −210.33), axis
> (−0.5635, 0.2059, −0.8000), α 0.0596, scale 502.88; cone near the apex
> (−22.91, 419.34, −739.01), a (0.8109, −0.3327, −0.4814), α 0.0828,
> margin 0.4813: 4.813e-1 m off every degeneracy (3.4e0 of the
> must-answer floor), refused `ruling_discriminant_straddle`

Reproduce with `CAD_FUZZ_SEED=0x2f2f352d9c50d36d CAD_FUZZ_EFFORT=1` at
`CAD_TOLERANCE_EPS=1e-12`. The pose sits 3.4 times the must-answer floor
from every degeneracy, and the section refuses there instead of answering.
Pin it as a deterministic row beside the fix (discipline §8).

## 2026-12-16 — another seed at 1e-12, on main (`heldrecords/mirrored-cross`)

PR 9336's hosted slow-set probe at ε 1e-12 drew seed `0xe64b3234af3f3fde`
(`CAD_FUZZ_SEED=0xe64b3234af3f3fde CAD_FUZZ_EFFORT=1`). It fails with one
mismatch on a "cone near an apex" pose:
- the apex is about `(-213.5, -548.5, 195.9)` at a scale of about 673 m,
  α ≈ 0.313;
- the partner's apex is about `(8.9, -801.3, 479.6)`, α ≈ 0.349;
- the margin is about −0.26.

It reproduces locally on `origin/main` at that seed and ε 1e-12, so it
predates PR 9336, which changes no code this fuzzer reads. Unclassified
beyond that: whether it is this row's straddle or a new mismatch is not
traced.

## Merged from `the-general-pose-cone-fuzz-row-fails-at-seed-0xadc3f60beda619bb`

A third seed of the same row, `0xadc3f60beda619bb`, failed at the default ε in slow-set probe run 49717612990 (2026-12-16, PR 9448's lane), as a mismatch against the traced section. Not traced: whether it is this straddle is open. Whoever takes this row replays all three seeds.

## 2026-12-25 — a seed at 1e-9 (LEVER, PR 10639's slow rows)

`CAD_FUZZ_SEED=0xe66a7fe93666b83b` at ε = 1e-9 fails the same row with one
refusal, `DiscriminantStraddle`, on a cone near its apex. It fails the same
way on `oneround/ev-definite-sign` at `35ae273702b`, before that PR. It was
not tried on main and is not traced.
The pose, with `CAD_FUZZ_EFFORT=1`: apex (−19.4027, 25.0716, −24.5584), axis
(−0.21352, −0.28377, 0.93482), α 0.070535, scale 32.33; the other apex
(−25.9705, 7.6377, 13.2892), axis (0.59846, −0.76726, 0.23055), α 0.073080.
It stands 1.609 m off every degeneracy, 1.41 of the must-answer floor.

## 2026-12-29 — another seed at 1.37e-12, out of cells (SECTARMS, the run on two nets)

`CAD_FUZZ_SEED=0xfdec14eb00c08b78 CAD_FUZZ_EFFORT=1` at
`CAD_TOLERANCE_EPS=1.37e-12` fails with one mismatch on a "cone near an apex"
pose: apexes about `(-11.86, 6.78, 24.28)` and `(-2.74, 14.86, 14.04)`, slopes
0.178 and 0.206, scale 33.8, margin −2.774, `4.403e-2` m off every degeneracy
(1.0 of the must-answer floor), refused out of `ruling_cells`. It is the same
with that branch's reading turned off.
