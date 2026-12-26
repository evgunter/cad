---
id: knots-map-and-restructure-refuse-a-moved-point-by-a-plain-assert
kind: issue
title: Knots::map and Knots::restructure refuse a moved point breakpoint by a plain assert in shipped code, not a typed refusal
status: open
opened: 2026-12-20
priority: P3
cost: C
---

Raised by PR 9692's review (n3). It predates that PR, which pins the behaviour (`a_dual_image_a_caller_states_is_refused` reads the message).

`geom_core::spline::Knots::map` (`crates/geom-core/src/spline/knot_values.rs`, `map`) returns `Result<Knots<U>, SplineError>`. A map that moves a point breakpoint to another point is still refused by `assert!(was.to_bits() == now.to_bits(), "Knots::map moved breakpoint …")`, a panic, in shipped code. `Knots::restructure` (same file) does the same through an `assert!` when its `fresh` entry moves a new breakpoint's point. Both document it under `# Panics` as the caller's contract broken.

So a caller with a `Result` in hand cannot handle the one refusal it is most likely to meet: a map that is not a lift, such as `|x| -x` from a breakpoint off zero. The process aborts instead. It also refuses `0.0 → −0.0`, which is a sign of zero and not a move.

What would close it: `map` answers a moved point with a typed `SplineError` (a variant naming the run and both values) and drops the assert. Whether `0.0`/`−0.0` counts as a move is decided in that change. `restructure`, whose `fresh` is the kernel's own entry, either keeps its panic or takes the same refusal, and the change says which.
