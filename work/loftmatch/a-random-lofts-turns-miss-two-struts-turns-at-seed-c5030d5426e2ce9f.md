---
id: a-random-lofts-turns-miss-two-struts-turns-at-seed-c5030d5426e2ce9f
kind: issue
title: The random lofts' turns read no turn at two struts where the blends turn, at seed 0xc5030d5426e2ce9f, least ε
status: open
opened: 2026-12-29
priority: P2
cost: M
---


## What

`a_lofts_turns_against_its_slices::a_random_lofts_turns_are_the_blends` (`crates/sweep/tests/a_lofts_turns_against_its_slices.rs:322`, slow set), a fuzz row added by LOFTMATCH's PR 10888, failed in the 12-28 nightly (run 52231440220, at ε 1.37e-12) on its seed:

```text
CAD_FUZZ_SEED=0xc5030d5426e2ce9f CAD_FUZZ_EFFORT=1
```

Case 248, n 4, degree 2: struts 1 and 2 of slab 0 read no turn (`[]`), where the blends show two each (cosines of 1.0, `short` from 1.1e-4 to 5.8e-3, one convex and one not).

GREEN lane B replayed that seed locally at the least ε: it fails on main `97d835719df`, at the nightly's own `2d867c8eb8` and at the 12-27 nightly's `654cfd53fa` alike, and passes at another seed. So it is a draw the row has not met before, not a move of a merge: held here, as a fuzz seed is, and not pinned. The row stays on random seeds.

## What would close it

Either the turns are read at those two struts, or the blends' turns there are shown to be within the least ε of none and the row's comparison allows for it. The seed above replays the case.

## A second seed, at the default ε

`CAD_FUZZ_SEED=0x4bfe028dd592166b CAD_FUZZ_EFFORT=1` fails the same way at
ε = 1e-9, on main `6d13b58b2e` as on PR 12269's branch, number for number. Case 2, n 6,
degree 2: strut 3 of slab 0 reads no turn, where the blends show two 0.0014 apart
in `v` (0.8488 and 0.8502, `short` 0.025 and 0.030, one convex and one not). So it
is not only the least ε, and `short` is far from any band.
