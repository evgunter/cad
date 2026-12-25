---
id: main-red-every-way-the-reach-ends-at-a-dual-at-1e-6
kind: issue
title: Main red at ε 1e-6: a blend's reach at a dual ends past the band where the row wants it in the band
status: open
opened: 2026-12-25
priority: P2
cost: E
---


`sweep::all review_reach_on_values::every_way_the_reach_ends_at_a_dual_is_its_bases`
(`crates/sweep/tests/review_reach_on_values.rs`) fails at ε 1e-6 on main at `3a8abf3b42` alone
(probe run 51718542533), and passes at the default ε. Two of its poses end otherwise there:

- `Slot(0.8721320343559642, 0.9121320353559642)` at 0.3: "want in band", and it answers
  `FaceClearance`, negative, at `-1.697e-5` against the band `(1e-6, 1e-5)`.
- `Bored` at 0.3: "want spent", and it answers `FaceClearance` at a margin of zero.

The first is a depth chosen for the default band (inferred from its digits, not checked). Not bisected, and not
looked for in another row's list beyond a search for its name. Found by the BOXFINISH lane of
`a-boxed-lofts-copies-census-as-the-nominal`, whose change does not reach it.
`two-blend-reach-rows-are-red-at-an-eps-of-1e-6` is the same family of rows.
