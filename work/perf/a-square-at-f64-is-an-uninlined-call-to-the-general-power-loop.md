---
id: a-square-at-f64-is-an-uninlined-call-to-the-general-power-loop
kind: issue
title: a square at f64 is a call to the general power loop, which the compiler does not inline
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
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

## Closed

`f64`'s `powi` answers `n == 2` with `self * self` and is `#[inline]`, so
a constant exponent folds the test and no call is left in any of the
scenarios below. The loop's square is `1 · (x · x)`, so no bit moves:
`powi_square_is_the_loops_at_the_edges` and `powi_square_is_the_loops`
compare the two at the edge cases and at bit patterns drawn from all of
them.

Most of the gain is the `#[inline]`. The `n == 2` answer takes a further
0.8% to 4.6% off the count, so both stay.

A dual asks its base scalar for `x²`, so at `f64` it takes the inlined
square with no edit, and `Dual<f64>`'s own `powi(2)` compiles to three
instructions with no loop. None of the scenarios below runs a dual.

Instructions per iteration at `a609516744`, before and after, one thread,
counted with callgrind on one local machine by `tools/scn` on
`analysis/speed/daily`. No hosted run took them again: a count depends on
the build and not on how busy the runner is. No time was read.

| | before | after | |
|---|---|---|---|
| `validate` | 8,743,442 | 8,104,369 | -7.3% |
| `extrude` | 8,194,819 | 7,253,039 | -11.5% |
| `union` | 24,139,916 | 21,233,233 | -12.0% |
| `revolve` | 13,996,290 | 13,071,855 | -6.6% |
| one hole cut in a plate with 99 (`onecut 99`) | 8,928,594,902 | 7,474,127,976 | -16.3% |

Two readings of the same build differ by up to 0.2% on the first four.
