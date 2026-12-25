---
id: main-red-the-reach-at-a-dual-row-is-red-at-1e-6-and-at-1e-12
kind: issue
title: Main red: the row that every way a blend's reach ends at a dual is its base's fails at 1e-6 and at 1.37e-12
status: open
opened: 2026-12-25
---


Red on clean main at `f3379865eb0`, at two of the three ε (1e-9 is green):

    CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p sweep --test all \
      --ignore-default-filter -E 'test(every_way_the_reach_ends_at_a_dual)'

`crates/sweep/tests/review_reach_on_values.rs:243`,
`every_way_the_reach_ends_at_a_dual_is_its_bases`. What it says:

- at 1.37e-12, `Slot(0.8721320343559642, 0.9121320353559642) at 0.3: want in
  band`, and the answers are `FaceClearance` and `RingClearance` at −1.41e-9,
  past that band's 1.37e-11;
- at 1e-6, the same slot wants "in band" and reads −1.7e-5, past 1e-5, and
  `Bored at 0.3: want spent` gets `FaceClearance` with its margin at zero.

So the slot's offsets look written for ε = 1e-9, where they put it in the
band, and the row asks for the same endings at every ε. Not traced further.
The row came in with `cb929b0d75b`. `Bored` ending on the floor and not the
cap may be the question of
`work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md`.
