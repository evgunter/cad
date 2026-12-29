---
id: a-spans-blossom-widens-an-enclosure-threefold-per-degree
kind: issue
title: A span's Bernstein row widens its enclosures threefold per degree, so a rational spline's speed stops certifying near degree 30
status: closed
opened: 2026-12-24
priority: P2
cost: E
refs: [the-volume-of-a-spline-wall-refuses-above-degree-eleven, a-rational-rims-power-form-has-a-width-floor-that-grows-threefold-per-degree]
closed: 2026-12-24
pr: 10431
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

**On a wall it costs time and stops nothing yet.** A raised quarter
cylinder's flux partials (`cell_measure_quotients`, true value zero in `v`)
stand 2.3e-8 wide at bidegree (13, 2), 6.2e-6 at (21, 2) and 1.1e-4 at
(25, 2). With the step taken exactly at a ratio of 0 or 1, in a scratch
build, they are 1e-11 or under at each. The solid's finish falls from 3.6 s
to 1.8 s at (25, 2) and from 10.5 s to 2.3 s at (29, 2), and its volume's
time from 10.7 s to 6.4 s at (21, 2). The volume's width does not move: that
is the cap's rim
(`a-rational-rims-power-form-has-a-width-floor-that-grows-threefold-per-degree`).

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
`Interval`, and the table above is within a few ulps times the degree.

## How it was closed

PR 10431. `pieces::span_row` past degree 11 is `convex_row`: the convex step,
in two triangles of steps, so its work is the degree's square where
the difference form's is the cube. Through degree 11 the difference form and
its bits stand.

**What it reached before the fix** (PR 10431's review, a quarter arc raised by
factors from 0.875 to 1.25): the acceleration bound was 36 at degree 29 and
2.7e4 at 33, against 2.75 sampled here, with a speed sup of 171 against 1.66.
At a 1 mm target
`nurbs_chord_count` read 19 chords from degree 2 to 25, 53 at 28, 339 at 31
and 1849 at 33, and refused from 34.

**After it**, at `Interval`, the same arc at degrees 2 to 150, weight spreads
up to 588: the speed is bounded in `[1.4135, 1.6570]` and the acceleration by
2.7455 at every one.
