---
id: main-red-a-thin-lemons-lune-refuses-its-rung-3-limb-at-1e-12
kind: issue
title: Main red at 1e-12: the thin lemon's lune refuses its rung-3 limb 2 in the profile revolve
status: open
opened: 2026-12-14
---


Found by SCALAR's `an-admitted-fit-is-a-pcurve-arm-of-its-own` lane (PR 9245): its gate ran this row at the 1e-12 row and it went red. Reproduced on a clean `origin/main` worktree at `60b1bd355`, so it is main's and not that branch's.

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep -E 'test(/a_thin_lemons_lune_and_half_take_no_row/)'`:

```
the_football_revolves.rs:857:37 (the_football_revolves::thin_lemon)
the lune, R -0.99999, r 1: an Euler operation refused: edge EdgeKey(3v1)'s description does not certify:
the analytic Intersection's rung-3 certificate refused — limb 2 (control-hull sup-norm bound) bounds the
carrier's distance from the spindle by 1.350767731087229e-12 m over 8.944255139453995e-3 m of it, which
does not clear the run tolerance
```

`thin_lemon` (`crates/sweep/tests/the_football_revolves.rs`) accepts only the profile door's `Escalated` refusal as a stand-down; the revolve's edge door refusing limb 2 at 1e-12 panics instead. Either the row's 1e-12 expectation or the rung-3 limb's bound at this band is stale.
