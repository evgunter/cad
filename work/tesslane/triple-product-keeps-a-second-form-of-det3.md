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

`geom_core::exact::det3` is the one body of the 3×3 determinant `a · (b × c)` at every `ExactRing` (an interval, the exact dyadic). It forms `b × c` and then dots it with `a`, 9 products. `geom_core::exact::triple_product` keeps the determinant's six-term form as an `Expansion`, `Σ a_i·(b_j·c_k)` with its six products summed apart, so the module holds two forms of one determinant side by side. Wherever an expansion is exact (every nonzero coordinate within `2^±300`), `triple_product`'s value is `det3`'s at the dyadic (the row `exact::ring::tests::triple_product_is_det3s_exact_value_within_its_range`). Outside that range the two can differ in value: a review measured 145 of 62,614 finite draws at `2^±700`.

It was kept because three readers read the components, not only the value:

- `geom_core::exact::harmonic_belly` forms `big_b = triple_product(axis, u_ref, n).scaled(b).compressed()`. `f64::harmonic_belly` reads its parts' and squares' `estimate()`s; `Interval::harmonic_belly` reads `enclose_expansion`, which folds the components into an interval one by one.
- topo `props/quad_lane.rs` `exact_record_volume` sums triple products, then folds each face's sums' components into `Interval`s and divides by 6. topo's props rows pin volumes by `to_bits`.
- `geom_core::exact::line_side` reads only the sign, which any form gives within the `2^±300` it reads the expansion in.

## What moves under one form

A probe compared the two forms over 200,000 draws, each scaled and compressed as `harmonic_belly` does. The values were always equal. The components differed in 4,908 draws (2.5%). The estimates of the value and of its square matched in every draw, but that is empirical, not proven. An enclosure folded from different components can have different bounds, so `Interval::harmonic_belly`'s enclosure and topo's polygon volume would move by ulps inside `f64`'s range. Near overflow, one form can overflow where the other does not.

## What landing it takes

Give `triple_product` the one body's form: its expansion summed as `det3` sums, `b × c` first and then the dot with `a`. Either write it through `det3` over an expansion type that is exact by construction, or write the nine expansion products in `det3`'s order beside a row that holds the two to one sequence of operations. Then run geom-core, topo and sweep at all three ε rows, and list every pinned bit, digest, volume and verdict that moves, including topo's bit-pinned volumes and any knife-edge verdict that flips. That list comes before any re-baseline, and each move is read for whether the new value is right. The new form has 9 products where the old has 12.
