---
id: the-ray-superset-rows-zero-direction-floor-can-come-up-short
kind: issue
title: The exact-integer ray row's floor of five draws with a zero direction component comes up short on some seeds
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Met by the gate of PR 12180, which touches neither `bvh` nor its test (run 52662795523, at
eps 1.37e-12; the other two tolerances of the run drew other seeds and passed).

`bvh::all ray_r2::candidates_are_a_superset_of_the_exact_integer_truth`
(`crates/bvh/tests/ray_r2.rs`) asks that its sweep meet at least five draws with a zero
direction component, and this seed gave four:

```
VACUOUS: bvh::ray exact-integer superset (R2) (boxes the ray TRULY meets 98, draws
containing a zero-extent (plane) box 78, draws with a zero direction component 4, ...)
```

It repeats with `CAD_FUZZ_SEED=0xd6821e2a4f64b7ce CAD_FUZZ_EFFORT=1`. The contract that the
row checks held on every draw, so the red says only that the sweep was thin. How often a
seed does this was not measured; the test's comment expects about 40 such draws.

The cure is to draw the zero component in a share of the cases by construction, and not to
lower the floor.
