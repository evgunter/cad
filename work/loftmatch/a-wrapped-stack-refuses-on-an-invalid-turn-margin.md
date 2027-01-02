---
id: a-wrapped-stack-refuses-on-an-invalid-turn-margin
kind: issue
title: A wrapped stack of three or four outlines refuses on some draws: whether two walls lie flat at a strut reads an invalid margin
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`sweep::all a_wrap_is_held_to_a_minkowski_oracle::random_stacks_are_their_hulls`
(`crates/sweep/tests/a_wrap_is_held_to_a_minkowski_oracle.rs:365`) lofts three
or four random convex outlines under `LoftMatch::Wrap`, and is red on some
draws. At ε 1e-9:

| seed | stack | where |
|---|---|---|
| `0x52eae844ac4726b6` | 1 | sections 1 and 2, strut 28 |
| `0x3055a` | 0 | sections 1 and 2, strut 5 |
| `0x3bef4` | 2 | sections 2 and 3, strut 15 |

Each is `SkinError::TurnUndecided` at a strut, whose source is
`Indeterminate { margin: Invalid, predicate: "geom_brep::ContactRead::Crossing" }`:
the reading of whether the two walls lie flat there has no value (NaN, or an
enclosure that was refused), so this is no pose near a band. Of 40 seeds
tried, 2 were red. All three fail alike on main `1fc0ccfb0d` and on
`lathe/loft-exact-wall`. In the second stack the last section is a lens of two
corners, 0.1 across.

The refusal came with the turning seam (PR 10888) and the row with the wrap
(PR 10979), a day apart, so whether these stacks built before 10888 has not
been read. If they did, this is a loss and is P1.

Found by a run of the loft set on `lathe/loft-exact-wall`. Reproduce:

    CAD_TOLERANCE_EPS=1e-9 CAD_FUZZ_SEED=0x3055a cargo test -p sweep --test all -- --exact \
      a_wrap_is_held_to_a_minkowski_oracle::random_stacks_are_their_hulls
