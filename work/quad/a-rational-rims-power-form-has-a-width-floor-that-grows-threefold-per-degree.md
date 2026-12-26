---
id: a-rational-rims-power-form-has-a-width-floor-that-grows-threefold-per-degree
kind: issue
title: A flat cap with a rational rim has a volume floor that grows about threefold per degree, and it stops a degree-25 spline wall
status: closed
opened: 2026-12-24
priority: P2
cost: M
refs: [the-volume-of-a-spline-wall-refuses-above-degree-eleven, a-spans-blossom-widens-an-enclosure-threefold-per-degree]
closed: 2026-12-24
pr: 10431
---

Found by LATHE's `lathe/quotient-degree`, asking what stops a spline wall
once the volume no longer refuses it for its degree. A wall's end row is
the rim of its solid's cap, so the cap reads a rational rim of the wall's
own degree.

## What

`centred_power` (`crates/geom-brep/src/props/rational_rim.rs`) turns a
span's Bernstein row into a power form about the span's middle. Its first
step sums `C(p, k)·Σᵢ (−1)^(k−i)·C(k, i)·bᵢ`, whose terms are as large as
`C(p, k)·2^k`, about `3^p` over the row, where the sum is of the row's own
size. At `Interval` the terms' rounding stays, and no piece count removes
it: `piece_form` re-expands the span's form, so it starts from that width.

**Measured** (release, a unit quarter arc as one rational Bézier span,
raised from degree 2 by a positive factor): the width of the vector area's
`z` component, by pieces.

| degree | 16 | 64 | 256 | 1024 |
|---|---|---|---|---|
| 2 | 4.9e-7 | 4.5e-10 | 5.0e-13 | 2.6e-13 |
| 13 | 4.2e-3 | 2.1e-6 | 3.1e-9 | 1.2e-9 |
| 17 | 1.0e-2 | 4.6e-6 | 8.1e-8 | 7.8e-8 |
| 21 | 3.8e-2 | 1.8e-5 | 6.2e-6 | 6.2e-6 |
| 25 | 2.2e-1 | 5.7e-4 | 5.0e-4 | 5.0e-4 |
| 29 | 3.8e-1 | 3.8e-2 | 3.8e-2 | 3.8e-2 |

A solid with that wall, 2 m tall, finishes at each degree and its volume
holds the closed form, and the volume's half-width is 2.2e-6 through degree
17, 2.6e-6 at 21, 1.8e-4 at 25 (the budget spent, 58 s) and 1.4e-2 at 29.
The wall is not what is wide: with the span blossom stepped exactly in a
scratch build, its own flux closes at one rate at every degree from 2 to 29
(1.0e-3 at round 0, 1.0e-6 at round 5), and the volume at 25 stayed at
1.7e-4.

## What it asks

A form of the rim's piece whose width does not grow with the cancellation:
the piece's own Bernstein row by restriction
(`geom_core::spline::blossom::restrict_segment`), expanded about its own
middle, or the integrand's Bernstein product read in that basis.

## Done when

The table's last column stays within a few tens of ulps of degree 2's
through degree 29, and a raised quarter cylinder of bidegree (25, 2) meets
the suites' resolution.

## How it was closed

PR 10431. Past degree 11 a span is held as the Bernstein rows of its Taylor
coefficients (`SpanForms::Bernstein`), and a piece reads each at its middle by
one sum over the row. The width by pieces, on the arc raised by a constant:

| degree | 16 | 64 | 256 |
|---|---|---|---|
| 5 (power form) | 5.1e-7 | 4.7e-10 | 4.9e-13 |
| 11 (power form) | 5.1e-7 | 4.9e-10 | 2.4e-11 |
| 29 | 5.2e-7 | 4.7e-10 | 4.9e-13 |
| 200 | 5.2e-7 | 4.7e-10 | 6.2e-13 |

A raise by an uneven positive factor has high differences that are truly
large, so the early rounds are looser and each round still closes at the
rule's rate: 1.5e-3 at 64 pieces and 4.1e-6 at 256 at degree 29.
