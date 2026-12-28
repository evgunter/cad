---
id: a-spline-walls-two-legs-near-the-least-eps-apart-spend-the-pairs-on-square-cells
kind: issue
title: A spline wall's two legs that stand a hundred ε apart at the least ε spend the pair budget, on cells cut across the direction in which the wall is straight
status: open
opened: 2026-12-28
priority: P3
cost: M
refs: [a-shared-edge-that-runs-down-two-near-legs-is-searched-as-one-piece-over-both, the-at-rest-gate-certifies-embedding]
---

## Finding

SECTARMS's bar again, once `a-shared-edge-that-runs-down-two-near-legs-is-searched-as-one-piece-over-both`
is out of the way. What is left is one spline wall against itself, `6v1`/`6v1`:
its two legs, facing each other across the gap. Main `4cd384029a8` with that one
change in scratch, `f64`:

| gap | ε | answer |
|---|---|---|
| 1e-3 m | 1e-9 | `Embedded`, 993 splits |
| 1e-5 m | 1e-9 | `Embedded`, 1,993 |
| 1e-6 m | 1e-9 | `Embedded`, 3,771 |
| 1e-7 m (100 ε) | 1e-9 | `Embedded`, 19,865, 15 s |
| 1.1e-8 m (11 ε) | 1e-9 | `Embedded`, 29,593, 31 s |
| 1.37e-10 m (100 ε) | 1.37e-12 | `Budget`, 65,517, 66 s |

**A gap of 5 ε is not in this row.** The band is 10 ε, and two parts of a
boundary that share nothing there have to stand more than that apart, so the bar
at 5 ε is rightly refused. It is refused as `Budget` where `BandGap` would say why.

## Cause

Two facing cells part along the line between them once each bends by less than
the gap, so along the legs a cell about the square root of the gap long is
enough. Across the bar the wall is straight and needs no cut at all. The walk
halves the longer side in metres (`Axes::Metric`), so it keeps the cells about
square: at 100 ε they are 7.8e-4 m along the legs and 7.8e-4 m across a bar
0.4 m wide. The pairs across the bar are the count.

## What a fix needs

A choice of the side to halve that looks at which way the two cells fail to part.
It decides cost and no verdict. It touches every ask, so it wants a measurement
over the suites first, which is why it is not a local change.

P3: no body is known that needs it at the default ε.
