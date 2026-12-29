---
id: the-random-corner-walls-loft-row-is-red-on-some-draws-at-any-eps
kind: issue
title: "The random corner-walls loft row is red on some draws at any eps: no loft through corner walls builds in its 30 trials, since PR 10577"
status: open
opened: 2026-12-26
priority: P2
cost: E
---



## What

`sweep::all a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume`
(`crates/sweep/tests/a_corner_walls_slices_stay_simple.rs:227`, slow set) asserts that at least
one of its 30 random lofts through corner walls builds. Whether one does depends on the draw:

| ε | seed | result |
|---|---|---|
| 1e-6 | the 12-25 nightly's | red |
| 1e-6 | `0x5eed1224` (local, at PR 10577's merge `27f4a1af8cc` and on main `a3c1da3fa4f`) | red |
| least | `0x7e8368108130f4bc` (hosted probe 51902614928, this branch) | red |
| 1e-6 | `0x883c6b4f49fd311e` (hosted probe 51902609691, this branch) | green |

A red tally reads like this one (least, `0x7e8368108130f4bc`): the lofts through corner walls end
`NotFinished` or `Skin`, and none is counted as built:

    {"CROSSING BUILT, corners true": 1, "built, corners false": 11, "crossing, corners false: Skin": 1, "crossing, corners true: NotFinished": 6, "crossing, corners true: Skin": 6, "simple, corners false: NotFinished": 3, "simple, corners true: NotFinished": 2}

Since it turns on the draw at every ε, it is not pinned (a pin at one ε would fail on the draws
that pass). It is held here, on GREEN's `main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`.
It has been this way since PR 10577 (LOFTMATCH) landed it.

## Fix

Read why a simple loft through corner walls is `NotFinished` (the "simple, corners true" trials):
a refusal to mend, or a draw that the row should not count as one that ought to build. Then make
the row's claim hold on every draw: count the lofts that ought to build and assert each of them,
not that one of thirty happened to.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0x7e8368108130f4bc cargo test -p sweep --test all -- --exact \
      a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume
