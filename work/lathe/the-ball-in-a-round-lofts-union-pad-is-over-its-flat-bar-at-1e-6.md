---
id: the-ball-in-a-round-lofts-union-pad-is-over-its-flat-bar-at-1e-6
kind: issue
title: The ball on a round loft's axis: the union's volume pad is 2.8e-3 at 1e-6, over the row's flat 1e-3, since PR 10914
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-30
pr: 12339
---


## What

`sweep::all a_ball_on_a_round_lofts_axis_is_inside_it::a_ball_on_a_round_lofts_axis_is_inside_it`
(`crates/sweep/tests/a_ball_on_a_round_lofts_axis_is_inside_it.rs:20`) holds each Boolean's
volume pad under a flat `1e-3`, whatever the run's ε. At ε 1e-6 the union's pad is
`2.7759306280564413e-3`:

    the union: ± 2.7759306280564413e-3

The volume is measured at `pinned_resolution(tol)`, which scales with ε, so the pad does too. It
has been red at 1e-6 since PR 10914 (LATHE, a ball in a loft) landed it: run locally at that merge
`01cd9885e8a` it fails the same way, and so on main `f0c54b3c50`. It passes at the default ε and
the least ε. Pinned red at 1e-6 at main's reading, on GREEN's
`main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55`.

## Fix

State the pad's bar from the run's ε (as the reading's resolution is), or measure at 1e-6 to a
pad under 1e-3, and unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact \
      a_ball_on_a_round_lofts_axis_is_inside_it::a_ball_on_a_round_lofts_axis_is_inside_it

## Closed 2026-12-30 (GREEN, lane C, PR 12339)

Since **LATHE PR 11816** ("An uncut lofted wall's volume is read once, along its
strips", merge `9157d0a93b6`) the union's pad at 1e-6 is within the row's flat bar.
The row's pin there failed with "and it passed" in the 12-29 nightly. It was bisected
in a release build: the render commit just before the merge still stops on the
pad, and from the merge the row passes. The pin is off.
