---
id: the-blend-doors-bound-retry-enters-its-size-at-f64
kind: issue
title: The blend door's bound retry enters the size it tries through a bare from_f64
status: closed
opened: 2026-12-13
priority: P3
cost: E
refs: [a-failure-reads-in-kernel-vocabulary]
branch: ux/blend-size
closed: 2026-12-24
pr: 10309
---

## Finding

PR 9168 (round 2) keeps a clearance refusal's stated bound only where
the whole clearance decision takes it: the blend door runs the request
again at 0.999 x the bound (`bound_that_holds`,
`crates/sweep/src/blend/build.rs:211`). The bound is a reading at
`f64` (`ClearanceFit::bound`, `crates/sweep/src/blend/mod.rs:2386`),
and the size it tries is built back at the door's scalar through a
bare `Real::from_f64`, at `crates/sweep/src/blend/build.rs:175` (the
fillet) and `:595` (the chamfer), each marked owed to this row.

## What would close it

The tried size formed at `T` from the request's own size: the bound as
a factor of the size asked (the room over the setback, which the
screens hold at `T` before they read it off), times `JUST_UNDER`
entered through a door that takes no `f64`, so neither site calls
`from_f64`.


## Closed (2026-12-24)

PR 10309. The retry is a question of its own (`sweep::blend::build::what_builds`), which forms each size it tries at the scalar of the request, from integers. No `from_f64` is left there.
