---
id: no-random-loft-through-corner-walls-builds-at-1e-6
kind: issue
title: At 1e-6 no random loft through corner walls finishes, so the slices-volume row counts none built, since PR 10577
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## What

`sweep::all a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume`
(`crates/sweep/tests/a_corner_walls_slices_stay_simple.rs:125`) wants at least one random loft
through corner walls to build. At ε 1e-6 none does: each such trial ends `NotFinished` or
`Skin`. Run locally with `CAD_FUZZ_SEED=0x5eed1224`, at PR 10577's merge `27f4a1af8cc` (LOFTMATCH,
which landed the row) and on main `a3c1da3fa4f` alike:

    {"CROSSING BUILT, corners true": 2, "built, corners false": 10, "crossing, corners false: Skin": 3, "crossing, corners true: NotFinished": 2, "crossing, corners true: Skin": 5, "simple, corners false: NotFinished": 2, "simple, corners true: NotFinished": 6}

The 12-25 nightly (its own seed) was red at 1e-6 the same way, and green at the default and least ε.
Pinned red at 1e-6 on any trial through corner walls that ends `NotFinished`, on GREEN's
`main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`.

## Fix

Read why a simple loft through corner walls is `NotFinished` at 1e-6 (the six "simple, corners
true" trials above): an ε-scaled reading that the corner walls' sizes do not admit, or a refusal
to mend. Unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x5eed1224 cargo test -p sweep --test all -- --exact \
      a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume
