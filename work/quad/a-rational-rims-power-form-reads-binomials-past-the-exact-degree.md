---
id: a-rational-rims-power-form-reads-binomials-past-the-exact-degree
kind: issue
title: A rational rim's power form reads binomials of the carrier's degree with no cap: inexact past degree 56, a panic from 126
status: closed
opened: 2026-12-20
priority: P3
cost: E
closed: 2026-12-24
pr: 10431
---


Found by `splice/binomial-row`'s sweep (2026-12-20), closing `work/splice/the-composite-arms-binomial-overflows-on-a-high-degree-carrier.md`.

## What

`centred_power` in `crates/geom-brep/src/props/rational_rim.rs` forms `cₖ = C(p, k)·Σᵢ (−1)^(k−i)·C(k, i)·bᵢ` and the shift's `C(k, j)·2^(j−k)` with `geom_core::spline::pieces::binomial`, each lifted as a point interval (`pt`). Its doc says "every factor exact". `p` is the carrier's degree, and nothing on the way in (`rational_edge_q_split`, `KnotVector::clamped`) caps it.

**By inspection, not run**: past `p = 56` a binomial is a rounded `f64`, so the point interval does not enclose the exact factor and the power form is not an enclosure; past `p = 125` the binomial's own `u128` fold overflows (`work/nurbs/the-binomial-folds-u128-overflows-past-degree-125.md`), a panic in dev. `piece_form`'s re-expansion reads `C(k, j)` for `k` up to the degree as well.

## What it asks

A typed refusal (`PropsError::QuadratureUnsupported`) for a carrier past `BINOMIAL_EXACT_MAX`, or binomials formed as enclosures. A row at degree 57.

## Closed

PR 10431. The power form, its shift and `piece_form`'s re-expansion read
`geom_core::spline::pieces::binomial_at` at `Interval`, which is the exact
point where an `f64` holds the integer and its enclosure where none does.
No carrier is refused for its degree. Held by
`props::rational_rim::tests::the_power_form_of_one_holds_at_every_degree`
(degrees 7, 56, 57, 58 and 130).
