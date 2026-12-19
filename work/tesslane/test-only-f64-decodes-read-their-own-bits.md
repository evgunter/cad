---
id: test-only-f64-decodes-read-their-own-bits
kind: issue
title: Fifteen test-only f64 decodes and rational decodes read an f64's bits themselves: each an independent oracle that stays, or a helper copy that could read geom_core::exact::decompose
status: open
opened: 2026-12-15
priority: P3
cost: M
---


Found while moving the exact arithmetic to one home (`the-exact-arithmetic-has-two-homes-in-five-copies`), by a sweep for `>> 52` and `0x7ff` decodes of an `f64` into an integer mantissa, then by shape (`leading_zeros`, `>> 52`, `frexp`, `ilogb`, `to_bits()` beside an exponent constant) over every crate's `src`. That unit moved every dyadic TYPE and every shipped decode onto `geom_core::exact::{Dyadic, decompose, exponent}`, except quantity's two, which sit below their home (`quantitys-f64-decode-sits-below-its-home`). Two shipped exponent reads, step-import's `in_range` and mesh's `cert::binade`, were found only by the shape sweep. These test-only decode helpers and rational types' decodes were left as they are, by ruling, for a mechanical unit of their own.

## The sites, classified

An oracle that shares the decode with the code it checks is no longer independent, so it stays. Every other site is a helper copy that could read `geom_core::exact::decompose`, or `Dyadic::of`, and lose its own bit decode.

- `topo/src/census/segment_fuzz.rs` `big` (counts of `2⁻¹⁰⁷⁴`): helper copy. The census code it checks reads no f64 decode.
- `topo/src/link/cone_fuzz.rs` `Rat::of` (a rational): helper copy.
- `topo/tests/the_fin_crown_winds_as_a_solid.rs` `exact` (units of `2⁻¹¹⁰⁰`): helper copy.
- `mesh/src/cert.rs` tests `exact_difference` (i128): helper copy.
- `geom-core/src/spline/blossom.rs` tests `Q::of` (a rational): helper copy.
- `geom-core/tests/exact_q/mod.rs` `from_f64` (a rational, also read by geom's tests): helper copy.
- `geom-core/tests/certification_door_differential.rs` `exact` (units of `2⁻¹⁰⁷⁴`): helper copy. The certification doors it checks read no f64 decode.
- `geom-brep/src/exact_q.rs` `Q::of` (a rational): helper copy.
- `geom/src/cover/tests/gauge_rows.rs` `semi_axes_exact`'s `decode`: helper copy.
- `geom-brep/src/polygon_orientation_rows.rs` `parts`: independent oracle of the code under test. It stays. `polygon_orientation` reads `geom_core::exact::exponent`, which is built on `decompose`, so this oracle must not read that decode too.
- `geom-core/tests/interval_exact_fuzz.rs` `decomp`: independent oracle, reproduced from a review harness, of geom-core's own exact arithmetic. It stays.
- `geom-core/tests/review_m5_pr2_scratch.rs` `split`, and `review_m5_pr2_scratch_hull.rs` `cmp_bound_vs_ratio`: independent oracles, from a review harness, of geom-core's own arithmetic. They stay.
- `mesh/src/cert.rs` tests `binade_is_the_largest_power_of_two_not_above`: its oracle masks the exponent field off the bits, the read `binade` itself no longer makes. It is an independent oracle of the code under test, and it stays.
- `interval-transcendentals/tests/review_fuzz_exact.rs` `decomp`: stays. That crate is a separate root below geom-core and cannot read it.

## What closing it takes

Each helper copy reads `geom_core::exact::decompose` or `Dyadic::of`. A fixed-point helper reads `Dyadic::parts` and shifts; a rational reads the dyadic's parts as `m / 2^-e`. Each oracle above gets a comment at its decode saying why it stays.
