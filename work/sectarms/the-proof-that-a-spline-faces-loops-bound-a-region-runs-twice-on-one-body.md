---
id: the-proof-that-a-spline-faces-loops-bound-a-region-runs-twice-on-one-body
kind: issue
title: The proof that a spline face's loops bound one region runs twice on a body that passes
status: open
priority: P3
cost: M
opened: 2026-12-24
---

## What

On a body that passes, `spline_trim::loops::loops_bound_a_region` runs twice
for each spline face with a ring: tier 3's region arm asks it
(`one_region::spline_region_error`), and then check 7's measure
(`props/quad_lane.rs`). The two ask the same function with the same band, so
the second answer is the first.

Measured by PR 10385's reviewer at opt level 1, a call: 30 ms at the median
and up to 291 ms on a degree-2 sheet with uneven nets; 15 ms and 318 ms on a
sheet of two cells. On the bilinear sheets of the suites it is 1.5 ms and at
most 15 ms.

## Why it is not handed on already

The at-rest gate's two halves meet in `validate::kept_via`, and the certified
half is a call of its own on the body (`validate_geometric_certified`), which
is handed none of the structural half's facts. The answer could travel in
`Tier3Facts`, which are kept per entity, once that half takes them.

## Done when

A body that passes runs the proof once for each such face.
