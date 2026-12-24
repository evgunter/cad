---
id: the-mate-solve-reads-the-platform-atan2
kind: issue
title: SolveScalar::solve_atan2 is a trait method only f64 and Probe still need; deleting it changes the range a read-back spin is quoted in
status: open
opened: 2026-10-03
priority: P4
cost: E
---

`SolveScalar::solve_atan2` (`crates/editor-core/src/mate/solve.rs`) is a trait
method whose lanes now all agree on the function: since ONEROUND's system-libm
unit (2026-12-04) `f64` and `Probe` read `Real::atan2`, the pinned `libm`, so
the platform dependence this row was filed for is gone. The box lanes read
`mate::solve::box_atan2` (the angle window's `geom::Azimuth` read, cut at −1).
Its one caller is the spin chart's current angle (`mate/value.rs`,
`Chart::spin`).

**What is left:** delete the trait method, by moving `f64` and `Probe` onto
`box_atan2`.

**Weigh first:** at `f64` the spin is not read only through its sine and
cosine. The gesture read-back quotes it, so through `box_atan2` a read-back
spin would leave `(−π, π]` for `(−1, τ − 1]`.

Re-banded P4 (2026-12-24, tracker clean-up): no answer differs across platforms any more, and what remains is one trait method.
