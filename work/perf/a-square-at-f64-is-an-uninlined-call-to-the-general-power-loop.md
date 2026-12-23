---
id: a-square-at-f64-is-an-uninlined-call-to-the-general-power-loop
kind: issue
title: a square at f64 is a call to the general power loop, which the compiler does not inline
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## The finding

Kernel code squares with `Real::powi(2)`, since at `Interval` that is the tight square. At `f64` it runs `powi_by_squaring`'s loop (`crates/geom-core/src/real.rs`), one call for each square, and the compiler does not inline it. So `Vec3::norm` makes three calls. Reading a unit vector by division took 14.4 ns through `norm` and 4.6 ns with the length written by hand, on one machine.

With the square inlined in `powi`, same machine, two star prisms of 80 sides (straight edges only), mean of the best time in three runs:

| | today | square inlined |
|---|---|---|
| build and finish | 84.3 ms | 79.7 ms |
| union | 209.0 ms | 197.6 ms |
| mesh | 1.53 ms | 1.57 ms |

**The fix:** answer `n == 2` with `self * self`, inlined, before the loop, at `f64` (and at a dual, if its rule allows). The loop makes the same product for a square, so no bit moves; `powi_exact_vs_naive_small_n` holds that up to `n = 3`. The figures are one local machine's and are not committed measurements: take them again on hosted CI.

Measured by a designer weighing what a stored direction holds (ONEROUND, PR 9965): `probe/lines_bench.rs` and `round-4-bench.txt` beside `design/what-a-moved-direction-holds/round-4.md`, `oneround/design-direction-1Edp` at `381fe8bff7`. The edit to `powi` is not in its patch.
