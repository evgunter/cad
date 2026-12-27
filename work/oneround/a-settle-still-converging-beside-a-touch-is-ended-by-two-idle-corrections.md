---
id: a-settle-still-converging-beside-a-touch-is-ended-by-two-idle-corrections
kind: issue
title: A march's settle that still converges beside a touch of unlike curvatures is ended for two corrections in a row that went the wrong way
status: open
opened: 2026-12-26
priority: P2
cost: M
---

The march's settle (`crates/geom-brep/src/ssi/march.rs`, `settle_with`) is
minimum-norm Newton. It ends on `SettleStop::Stall` once two corrections in a
row do not lower its lowest residual. Beside a touch the residual is quadratic
across the locus, `f = (k·y² + z²)/2`, `k` the ratio of the two relative
curvatures in the state's own units (a chart's parameters stretch it). Where
`k` is one, each correction quarters the residual. Where it is not, the
corrections zigzag across the flatter direction: the residual rises for some
corrections and falls below its lowest after them. From a ratio of 60 up, the
rise lasts two, and the settle is ended while it converges.

On that model, 2,000 random starts one metre from the touch for each `k`, the
target a residual of 1e-11:

| k | ends under the kernel's two stops (two idle, 64 corrections) | most corrections with no stop |
|---|---|---|
| 1 | all at the target | 18 |
| 10 | all at the target | 50 |
| 20 | 1832 at the target, 168 at the count | 70 |
| 30 | 13 at the target, 1987 at the count | 121 |
| 50 | 17 at the target, 1983 at the count | 141 |
| 60 | all on `Stall` | 143 |
| 100 | all on `Stall` | 246 |
| 1000 | all on `Stall` | 951 |

With no stop every start reaches the target. The count (`SSI_NEWTON_ITERS`)
ends a settle only at ratios of about 20 to 50. How it was taken: each start
at a uniform random angle on the unit circle, the step
`−f·∇f/|∇f|²`, the kernel's bookkeeping of the lowest residual, and its target
on the residual alone.

**It refuses bodies.** The barrel of `a_rod_through_a_lofted_wall.rs`
(half-widths 1, 1.3, 1) with an upright rod of radius 0.01 or 0.02, 1000 ε
deep, `y` 0.03, at ε 1e-9 (the review of PR 11605):

| idle limit | count | settles | ∪ ∖ |
|---|---|---|---|
| 2 (the kernel's) | 64 | all 264 end on `Stall`, none kept | refused, `Unaccounted` |
| 2 | 1024 | not traced | refused, `Unaccounted` |
| 8 | 64 | 1968 at the target, 204 at the count and not kept | build |
| 8 | 256 | 2070 at the target, at most 168 corrections | build |

So a larger count alone cures nothing here.

**It also ends a settle early at a crossing.** Two branches at `±h`, `h` 1e-4,
at ε 1e-6, from a start at `0.05·h`: `Stall` at a residual of 0.005 ε, kept,
and 95 ε from the crossing.

DESIGN `[failure]` has an iteration stop on its own progress. The question is
what no progress is for a settle that zigzags.

**Done when** a settle that still converges is not ended by its idle rule,
those rods build at 1e-9, and what a settle costs is measured before and after,
with the settles that end on `Stall` today and should.
