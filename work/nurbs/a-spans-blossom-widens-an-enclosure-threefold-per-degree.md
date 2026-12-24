---
id: a-spans-blossom-widens-an-enclosure-threefold-per-degree
kind: issue
title: A span's Bernstein row widens its enclosures threefold per degree, so a rational wall's volume runs out of budget at degree 25
status: open
opened: 2026-12-24
priority: P2
cost: E
refs: [the-volume-of-a-spline-wall-refuses-above-degree-eleven]
---

Found by LATHE's `lathe/quotient-degree`, asking what stops a rational
wall once the quotient statement has no degree ceiling.

## What

`geom_core::spline::pieces::blossom` steps `d[jj−1] + (d[jj] − d[jj−1])·ratio`.
The step reads `d[jj−1]` twice, so at `Interval` its width is
`2·w(d[jj−1]) + w(d[jj])` or so, three times its operands', even where the
ratio is exactly 0 or 1 and the true answer is one of the two operands. On
a Bézier span every ratio is 0 or 1. The rounding of the first level's
differences then grows by three at each level, to about `3^p·2⁻⁵³` of the
coefficients' scale.

**Measured** (`speed_pieces` at `Interval`, a Bézier of points
`(i, 0.1·(i mod 2), 0)` and weights alternating 1 and 1.5, one piece): the
widest coefficient of `W²`, whose value is about one.

| degree | widest `W²` coefficient | `3^p·2⁻⁵³` |
|---|---|---|
| 20 | 5.2e-7 | 3.9e-7 |
| 28 | 3.4e-3 | 2.5e-3 |
| 33 | 1.2 | 0.62 |
| 40 | 9.1e5 | 1.3e3, squared over two |

At degree 36 a coefficient of `W²` reaches below zero, and at 31 the speed
floor of that curve has already gone negative.

**It is what stops a rational wall next.** A solid with a raised quarter
cylinder for its wall, finished and its volume read to the suites'
resolution (`f64` body, release build, 4 vCPUs):

| bidegree | finish | volume | half-width of the volume |
|---|---|---|---|
| (13, 2) | 0.7 s | 1.9 s | 2.2e-6 |
| (17, 2) | 1.2 s | 3.3 s | 2.3e-6 |
| (21, 2) | 1.4 s | 10.7 s | 2.6e-6 |
| (25, 2) | 3.6 s | 58 s | 1.8e-4 |
| (29, 2) | 10.5 s | 68 s | 1.4e-2 |

Each holds the closed form. From degree 21 the flux partials' own width
(`cell_measure_quotients`: `6e-6` at 21, `1.1e-4` at 25) costs the
quadrature rounds, and at 25 it spends its budget short of the resolution.
A product at those degrees costs milliseconds; the rounds are what cost.

The certification home, `spline::blossom::restrict_segment`, steps by a
convex form and does not do this.

## What it asks

A step that reads each operand once: the convex form
`d[jj−1]·(1 − ratio) + d[jj]·ratio`, or the operand itself where the ratio is
exactly 0 or 1. It moves low-degree bits at every scalar, and node
identities at `Sym`, so it is its own change. Weigh the equal-operand
case: a constant row reads an exact zero difference today.

## Done when

A degree-40 rational Bézier with weights in `[1, 1.5]` meters its speed at
`Interval`, and the table above is within a few ulps times the degree. A (25, 2) wall's volume meets the resolution.
