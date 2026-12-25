---
id: the-line-patch-arms-binomial-weights-pass-2-53-on-a-high-degree-patch
kind: issue
title: The line × patch arm's Bernstein product forms its binomial weights in f64 with no degree cap: inexact from patch degree 15, a panic from 63
status: closed
opened: 2026-12-20
priority: P3
cost: E
closed: 2026-12-24
pr: 10431
---


Found by `splice/binomial-row`'s sweep (2026-12-20), closing `work/splice/the-composite-arms-binomial-overflows-on-a-high-degree-carrier.md`.

## What

`Form::times` in `crates/geom-brep/src/curve_face/line_patch.rs` (the line × spline patch arm's tensor Bernstein product, read by `Walk::gradient_boxes` for the quotient-rule numerators `w·∂r − r·∂w`) forms each weight as `C(du, i)·C(du′, k)·C(dv, j)·C(dv′, l)` in `f64` and divides by `C(du + du′, i)·C(dv + dv′, j)`, lifting each with `T::from_f64` as "an exact small integer". The degrees are the chart's (`Cut::of`), which nothing caps.

**Computed, not run**: on a patch of degree `p` both ways, the product's divisor `C(2p − 1, ·)·C(2p, ·)` passes `2⁵³` at `p = 15` and the weight's four-fold product at `p = 16`. Past there the lifted weights are rounded, so at `Interval` the numerator boxes need not enclose and a cone test's sign can be read from them. At `2p ≥ 126` (`p ≥ 63`) the divisor's own binomial `C(2p, ·)` overflows `pieces::binomial`'s `u128` fold (`work/nurbs/the-binomial-folds-u128-overflows-past-degree-125.md`), a panic in dev.

`work/splice/the-spline-chart-cell-walk-is-written-twice.md` names this product as one of three copies of the cell algebra; this row is its exactness, not its duplication.

## What it asks

A typed refusal (`PatchRefusal`, as the composite arm refuses past `QUOTIENT_MAX_DEGREE`) for a chart whose products pass the exact binomials, or weights formed as enclosures (`derivative::row_product`'s exact numerators and one division). A row at the first degree that passes.

## Closed

PR 10431, by the row's second way: `Form::times` forms its weights and its
divisors from `geom_core::spline::pieces::binomial_at`, an enclosure where
no `f64` holds the integer, so no patch is refused for its degree and none
panics. Held by `curve_face::line_patch::rows::a_forms_product_encloses_at_every_degree`.
