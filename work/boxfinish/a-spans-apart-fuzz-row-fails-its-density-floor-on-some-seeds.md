---
id: a-spans-apart-fuzz-row-fails-its-density-floor-on-some-seeds
kind: issue
title: The fuzz row of the stage's bounds fails its own count floor on some seeds
status: closed
priority: P3
opened: 2026-12-24
closed: 2026-12-25
pr: 11020
---

`no_bound_is_past_the_distance_of_two_points_on_the_spans`
(`crates/geom-brep/src/curve_pair/spans_apart_rows.rs:516`) went red once at
`CAD_FUZZ_SEED=0x897844cc620952fa`, effort 1: "33 of 733 bounds near". Its
claim held, that no bound is past the distance. What failed is the floor
beside it, that more than one bound in twenty is over half the distance, so
that the claim is not empty: 50 draws gave 4.5%.

The seed varies per run, so a red gate can come from the draw alone. Met on
PR 10606's branch, which does not touch that reader.

Done when the floor holds at any seed: a count over more draws, a lower
floor, or near pairs drawn on purpose.

## Closed by PR 11020

The floor is gone from the search, which asserts its claim alone. That the
claim is not empty is held by pairs built near, one for each pair of kinds
(`the_greatest_bound_is_near_the_distance_of_spans_that_bulge_together`): at
both scalars the greatest bound is over nine tenths of the distance.
