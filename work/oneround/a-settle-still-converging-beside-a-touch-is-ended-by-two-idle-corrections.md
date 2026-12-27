---
id: a-settle-still-converging-beside-a-touch-is-ended-by-two-idle-corrections
kind: issue
title: A march's settle that still converges beside a touch of unlike curvatures is ended for two corrections in a row that went the wrong way
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-27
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

## Closed

No reading of the residual tells a settle that converges from one that does not.
Beside a touch it rises between one lowest and the next, more often the higher the
ratio, and at a near miss it rises again and again too. So `settle_with` has no
stall rule: a settle ends at its target or at its count, `SSI_NEWTON_ITERS`, now
256.

The tables above ask the target of the residual alone. The settle asks it of the
state's place too, which takes about twice the corrections: at most 213 at a ratio
of 30, 440 at 100 and 1422 at 1000, from 600 starts. So at a ratio of about 60 and
up some settles spend the count, their residual long within ε.

Of 21 rods grazing the barrel at 1e-9 (radius 0.002 to 0.4, depth 30, 1000 and
10,000 ε), the union and the difference build on 20 where they built on 9. The one
left is a radius of 0.002, 30 ε deep, which escalates.
`a_thin_rod_grazing_the_bulge_builds` holds two of them.

The ratio is in the chart's own units, so a stretched chart raises it. That is left
to `ssi/a-marchs-state-has-two-units-for-its-step-and-its-turn`.

**Not done of what this row asked**: the cost before was not measured, and neither
was how many settles ended on `Stall`. After, one that never reaches its target costs
256 corrections, about 2.6 ms, and spent counts are about 0.1% of the time of the 363
sweep tests that settle at all, at ε 1e-9. That was measured with the settle's
correction the shortest in metres, which is not what landed, and those tests hold no
graze at the least ε, where two settles in five spend the count
(`a-graze-at-the-least-epsilon-spends-the-settles-count-on-two-in-five`).
