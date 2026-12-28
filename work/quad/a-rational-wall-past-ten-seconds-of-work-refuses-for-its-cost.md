---
id: a-rational-wall-past-ten-seconds-of-work-refuses-for-its-cost
kind: issue
title: A rational spline wall whose degrees and spans ask more than some ten to thirty seconds of work refuses, because reading it takes too long
status: open
opened: 2026-12-24
priority: P3
cost: H
---


Filed by LATHE's `lathe/quotient-degree` (PR 10431), which let the lane read
every degree and then stopped it for the time that it takes.

## What

`patch_bound::TooCostly::check` prices a rational patch at
`cells·P·Q·(P + 3Q)`, `P = p + 1` and `Q = q + 1`, and refuses past 22,000: the
volume (`PropsError::WallCostly`) and the derivative bounds
(`PatchBoundError::TooCostly`). No bound fails there. A patch whose products
stay within the exact binomials' degree is read whatever it costs: to degree 11
for the volume and 18 for the bounds, as before the PR.

**Measured** (release, CPU seconds of `import_step`, a solid 2 m tall with one
elliptic wall; bold is refused):

| wall | (16, 16) | (18, 18) | (29, 29) | (64, 64) | (64, 1) | (100, 1) | (200, 1) | (2, 29) | (2, 64) |
|---|---|---|---|---|---|---|---|---|---|
| with the price | 8.0 | **0.1** | **0.5** | **9.2** | 3.6 | 6.4 | **1.8** | 4.0 | **0.03** |
| with none | 7.2 | 12 | 54 | over 100 | 3.3 | | | 4.4 | 17 |

By spans: (29, 1) in 10 takes 11 s, (13, 3) in 6 by 2 takes 12 s, and (29, 1) in 20
is refused, 21 s without the price. On the review's machine, some 1.5 times
slower, the longest it found that is read is (12, 2) in 25 spans, 26 s.

The price counts the spans of the whole patch, also for a face that covers a
few of them. Such a face can refuse for work that it would not ask.

## What it asks

A hull whose cost is the degree's own, as `props::rational_rim`'s Bernstein
rows are read (one sum a row at a piece's middle, and a hull for the rest).
The `v` lines are cut again for every part of `u`, which is why `q` weighs
three times `p`. Nobody has met a wall of such a degree.

## Done when

(29, 29) imports in the time that (16, 16) takes.
