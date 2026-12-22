---
id: dyadic-bounds-are-wider-than-one-step-below-the-normal-range
kind: issue
title: Dyadic::bounds is up to three steps wide below f64's normal range, where floor and ceil would give one
status: open
opened: 2026-12-15
priority: P4
cost: E
---


Found in the review of PR 9329.

## What

`geom_core::exact::Dyadic::bounds` (and `ratio_bounds`, which shares its rounding) enclose the exact value at every magnitude. Below `f64`'s normal range they are wider than they need be. The free function `scaled_toward` in `crates/geom-core/src/exact/dyadic.rs` scales the value's top bits exactly to a count of the least subnormal step, then `steps * pow2(-1074)` rounds that count to the NEAREST subnormal before `next_down` / `next_up` steps outward once. So:

- in the subnormal range, `[2⁻¹⁰⁷⁴, 2⁻¹⁰²²)`, the bounds are up to three steps wide;
- in `(2⁻¹⁰⁷⁵, 2⁻¹⁰⁷⁴)` the far end can be two steps from zero: `3·2⁻¹⁰⁷⁶` reads `(0, 2·2⁻¹⁰⁷⁴)`.

The doc of `bounds` states each range's width as today's means, and the row `bounds_enclose_the_exact_value_at_every_magnitude` holds each range to it.

## What closing it takes

In `scaled_toward`'s sub-range path, round the exact step count directed: `steps.floor()` for the lower end, `steps.ceil()` for the upper, each then times `2⁻¹⁰⁷⁴`. Both are exact operations on a normal `f64`, so no outward step follows. A value below the normal range then has bounds one step wide, `[⌊s⌋, ⌈s⌉]·2⁻¹⁰⁷⁴`. Tighten the doc and the row's widths to one step there. Mesh's built points read these bounds (`HPoint::bounds`, `estimate`), so their candidate boxes and reported `at` values move by a step at subnormal scale; read each move.
