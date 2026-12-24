---
id: two-cones-that-cross-aslant-at-one-apex-run-out-of-pairs-in-two-of-their-four-ops
kind: issue
title: Two cones of 45 and 30 degrees that cross aslant at one apex run out of pairs in their union and in the wider less the narrower
status: open
opened: 2026-12-24
priority: P2
cost: E
refs: [10264, 10452, 10463]
---

## Finding

Two cones of height 1 tipped at one apex, half-angles 45° and 30°, the second
turned about the apex by half their sum, 37.5°, about the axis `(1, 0.3, 1)`
(`cone` and `one_wrap_edge` in
`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`). Asked for their
embedding at ε 1e-9 with PR 10264 and the section ellipse's closed form in:

- the union: refused, `Budget { Pairs }`, after 65,515 splits, 24 s;
- the 45° cone less the 30° one: refused alike, 65,526 splits, 21 s;
- the intersection and the 30° less the 45°: embedded.

Without the closed form both refuse in about 2 s, at the ellipse. With it
they get past the ellipse and stop at another pair, two cone faces.

With PR 10463 merged in, and PR 10452 that it stands on, both are embedded:
773 and 664 splits, under 2 s each (optimisation level 1, one run each). Which of
the two frees them was not measured, and the pair was not traced.

## Close when

Both are embedded on main. A row then holds them, beside
`two_cones_united_at_one_apex_are_embedded_across_their_section_ellipse`.
