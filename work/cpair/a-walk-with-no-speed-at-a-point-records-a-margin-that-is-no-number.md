---
id: a-walk-with-no-speed-at-a-point-records-a-margin-that-is-no-number
kind: issue
title: The curve-pair walk records margins that are no number: 357 at each ε, on SpeedNear and Crosses
status: open
opened: 2026-12-27
priority: P3
cost: E
---

A full K sweep on 2026-12-27 (run 52071435697, PR 11838's branch, on main `a4000e889c9`)
records 357 invalid margins at each of the three ε: 238 at
`PairWalkRead::SpeedNear` and 119 at `PairWalkRead::Crosses`
(`crates/geom-brep/src/curve_pair/walk.rs`). They are every invalid margin of the
sweep, and rule 1 of k-lint flags each. The ones the lint prints are in
`corpus/kitchen_sink`, with `|m|` NaN.

**By reading, not traced:** `near` reads the curve over `reach / half`, `half`
half its speed at the point, and `crosses` divides by the pair's sine. Where
either is zero the length is no number, and so is what is read over it.

**No wrong answer is known from it.** Both sites take "not proved" where the
margin is no number: `SpeedNear` falls to the other bound, and `crosses` says
`false`.

**Done** when the two sites ask no question where there is no speed or no angle,
or the row says why the question is right.
