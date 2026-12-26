---
id: the-split-edges-measure-asks-a-resolution-finer-than-1e-6
kind: issue
title: The split edge's trimmed-lane row asks for a 1e-9 resolution, which 1e-6 refuses, since PR 10212
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## What

`sweep::all split_edge_fitted_rows::the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range`
(`crates/sweep/tests/split_edge_fitted_rows.rs:404`) asks the measure for a fixed resolution of
`1e-9` ("a nanometre of width" on a body two millimetres across). At ε 1e-6 the measure refuses
it as finer than ε:

    the trimmed lane measures the body: ResolutionFinerThanEps { resolution: 1e-9, eps: 1e-6 }

It has been red at 1e-6 since PR 10212 (SECTARMS, an image crosses the seam, part 3) changed the
row from refusing its sub-range to measuring it: run locally at that merge `7af59c3108f` it fails
the same way, and so on main `f0c54b3c50`. It passes at 1e-9 and at the least ε. Pinned red at
1e-6 at main's reading, on GREEN's `main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55`.

## Fix

Ask for a resolution that the run's ε admits (`topo::test_support::pinned_resolution(tol)`, or
one stated in ε), and unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact \
      split_edge_fitted_rows::the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range
