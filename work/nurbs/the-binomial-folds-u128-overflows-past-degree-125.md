---
id: the-binomial-folds-u128-overflows-past-degree-125
kind: issue
title: pieces::binomial's u128 fold overflows past n = 125: a panic in dev and a wrapped value in release, with no refusal
status: open
opened: 2026-12-20
priority: P3
cost: E
---


Found by `splice/binomial-row`'s sweep (2026-12-20), closing `work/splice/the-composite-arms-binomial-overflows-on-a-high-degree-carrier.md`.

## What

`geom_core::spline::pieces::binomial` folds `acc * (n − j) / (j + 1)` in `u128` and documents exactness only for `n ≤ BINOMIAL_EXACT_MAX` (56). It says nothing about larger `n`, and it has callers that do not cap their degree (`work/splice/the-line-patch-arms-binomial-weights-pass-2-53-on-a-high-degree-patch.md`, `work/quad/a-rational-rims-power-form-reads-binomials-past-the-exact-degree.md`).

**Computed, not run**: the running product `C(n, j)·(n − j)` first reaches `2¹²⁸` at `n = 126` (for `k` in 61..=65), and at `n = 127` for 14 values of `k`. There the fold panics with `attempt to multiply with overflow` in dev; in a profile with overflow checks off it wraps and returns a wrong integer cast to `f64`. For `57 ≤ n ≤ 125` it returns a rounded `f64`, which the doc's exactness bound already implies.

The capped callers are safe: `derivative::product` (`row_product`) and `compose`'s `binom_table` refuse or return NaN past 56 before calling it.

## What it asks

A `binomial` that cannot panic or wrap on any `usize`: a typed answer past its exact degree (an `Option`, or NaN as `compose::binom_row` does past its cap), or a documented precondition that every caller checks. A row at `n = 126`.
