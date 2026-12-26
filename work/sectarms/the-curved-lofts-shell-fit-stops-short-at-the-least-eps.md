---
id: the-curved-lofts-shell-fit-stops-short-at-the-least-eps
kind: issue
title: Shelling the curved loft: the wall's fit reaches its sample cap off the pinned reach at the least eps 1.37e-12
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## What

`sweep::all encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit`
(`crates/sweep/tests/encl_curved_loft_shell.rs:228`, from PR 10212) is red at the least ε,
1.37e-12, and green at 1e-12, on main `a3c1da3fa4f` (run locally):

    eps 1.37e-12: the fit stopped at 1.3933457790761865e-10 on (62, 35)

The row wants the wall's fit to reach the sample cap at `SADDLE_WALL_CAP_REACH` within 1e-14. PR
9580 (ONEROUND) moved the least ε the gate runs from 1e-12 to 1.37e-12, and the 12-25 nightly was
the first to run it there. Pinned red at the least ε at main's reading, on GREEN's
`main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`.

## Fix

Say what the fit reaches at each ε the gate runs (the reach moves with ε), or pin the reach per
ε. Unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 cargo test -p sweep --test all -- --exact \
      encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit
