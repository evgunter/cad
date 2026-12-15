---
id: triple-product-keeps-a-second-form-of-det3
kind: issue
title: geom_core::exact::triple_product keeps a six-term second form of det3, because three readers read its expansion's components
status: open
opened: 2026-12-15
priority: P3
cost: M
---


Left by the unit that gave the exact arithmetic one home (`the-exact-arithmetic-has-two-homes-in-five-copies`), by ruling.

## What

`geom_core::exact::det3` is the one body of the 3×3 determinant `a · (b × c)` at every `ExactRing` (an interval, the exact dyadic, an expansion). It forms `b × c` and then dots it with `a`, 9 products. `geom_core::exact::triple_product` keeps the determinant's six-term form at `Expansion`, `Σ a_i·(b_j·c_k)` with its six products summed apart, so the module holds two forms of one determinant side by side. They are one value wherever an expansion is exact (the row `exact::ring::tests::det3_at_an_expansion_and_triple_product_are_one_value`), but not one set of components (`the_two_forms_hold_one_value_in_different_components`).

It was kept because three readers read the components, not only the value:

- `geom_core::exact::harmonic_belly` forms `big_b = triple_product(axis, u_ref, n).scaled(b).compressed()`. `f64::harmonic_belly` reads its parts' and squares' `estimate()`s; `Interval::harmonic_belly` reads `enclose_expansion`, which folds the components into an interval one by one.
- topo `props/quad_lane.rs` `exact_polygon_volume` sums triple products, then folds the sum's components into an `Interval` and divides by 6. topo's props rows pin volumes by `to_bits`.
- `geom_core::exact::line_side` reads only the sign and `is_finite`, which any form gives.

## What moves under one form

A probe compared the two forms over 200,000 draws, each scaled and compressed as `harmonic_belly` does. The values were always equal. The components differed in 4,908 draws (2.5%). The estimates of the value and of its square matched in every draw, but that is empirical, not proven. An enclosure folded from different components can have different bounds, so `Interval::harmonic_belly`'s enclosure and topo's polygon volume would move by ulps inside `f64`'s range. Near overflow, one form can overflow where the other does not.

## What landing it takes

Make `triple_product` read `det3` at `Expansion`. Then run geom-core, topo and sweep at all three ε rows, and list every pinned bit, digest, volume and verdict that moves, including topo's bit-pinned volumes and any knife-edge verdict that flips. That list comes before any re-baseline, and each move is read for whether the new value is right. The new form has 9 products where the old has 12.
