---
id: at-one-seed-the-draft-beside-rows-distance-oracle-stops-short-on-a-thin-wedge-and-calls-a-clear-ball-deep
kind: issue
title: At one seed, the random-draft row's distance to a thin added wedge has not converged after 4,000 rounds, so it calls a ball 0.19 deep that is 0.20 clear, and the right Clear reads as silent
status: open
opened: 2027-01-01
priority: P2
cost: E
---



## What

`crates/sweep/tests/draft_beside.rs`, `a_random_draft_beside_another_solid_is_the_draft_alone`, was red at the least ε in the 1-1 nightly (run 53094285099, main `47484b3620`) at its seed, and replays red on main `d563f8d3dab` (GREEN lane B, round 17):

    CAD_FUZZ_SEED=0xd3ef7a62a36a4f0b CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1.37e-12

Draw 35 drafts four walls of a five-sided prism (z from 0 to 2) by a slope of -0.0099 about z0 = 1, beside a ball of radius 0.809 centred at (0.1446, 1.3943, 0.1597). The draft says the pair clear, and the row fails on `assert_ne!(says, Said::Clear, "silent, {deep}")` with `deep` = 0.1865.

**The draft is right and the row's oracle is wrong.** With that slope the wedge a turned wall adds lies above z0, where the wall leans out; the ball reaches z = 0.969 and no higher, so it cannot meet the wedge. The row's `distance` (Dykstra, 4,000 rounds of projection onto each half-space) has not converged on that wedge: its two long faces meet at 0.0099 rad, and alternating projections close such an angle slowly. Replayed in plain Python with the row's own half-spaces for the wall facing the ball:

| rounds | depth the oracle reads | the point it stops at | worst half-space it breaks |
|---|---|---|---|
| 4,000 (the row's) | 0.1865 | z = 0.434 | by 5.6e-3 |
| 40,000 | -0.1867 | z = 0.984 | by 1.6e-4 |
| 400,000 | -0.2001 | z = 1.000 | by 3.6e-14 |

So the ball is 0.200 clear, the draft's Clear is the closed form, and no wrong body is served. The nightly's attribution said it passed on its retry at the same sha; that retry did not replay this draw.

It is a fuzz seed, held here and not pinned.

**A second seed, at 1e-9**: `CAD_FUZZ_SEED=0xdd89cbe5d1bfe3c5 CAD_FUZZ_EFFORT=1`, draw 48, four walls turned by 0.0046 beside a ball of radius 0.041 (run 53272904813, on `oneround/line-against-a-cone`, which changes nothing that it reads). The oracle stops at 0.0131 deep, its point past a half-space by 1.2e-3. Solved exactly from the same half-spaces the ball is 0.233 clear, nearest at z = 1.

## Done when

The row's distance is exact, or checks that its point lies in every half-space to within a bar and draws again where it does not, so a thin wedge is not read as deep; and this seed is kept as a case the row replays, passing.
