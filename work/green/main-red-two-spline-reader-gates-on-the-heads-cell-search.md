---
id: main-red-two-spline-reader-gates-on-the-heads-cell-search
kind: issue
title: Main red: two gates refuse the knots that the head's cell search reads
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Read on a clean checkout of main at `077fd09b20`. Two gates of
`scripts/run-gates.sh` exit 1, both on `sectors` in
`crates/topo/src/clearance/part_distance.rs`:

- `breakpoints-by-hand.sh`: line 2635 collects a spline's breakpoints by
  hand, `knots.knots().to_vec()` and then `dedup`. The one home is
  `breakpoints()`.
- `knots-f64-interim.sh`: `crates/topo` goes from 34 readers of the interim
  `f64` accessors to 36, by `knots_u_f64_interim` and
  `knots_v_f64_interim` a few lines above.

The lines came with `814716a657`, merged by PR 10484. Every branch that
merges main reads both reds.

Done when both gates pass on main.
