---
id: exactly-zero-guards-a-division-it-cannot-see-at-f64
kind: issue
title: exactly_zero is used as a singularity guard, though at f64 it is false by design
status: closed
opened: 2026-12-01
closed: 2026-12-09
priority: P3
cost: E
pr: 8876
---


`SolveScalar::exactly_zero` (`crates/editor-core/src/mate/solve.rs`
near line 101) is documented as a tightening: "a point enclosure of
zero; never at `f64`, whose zero is read exactly anyway. It asks no
predicate and skips none". The `f64` impl returns `false`
unconditionally (solve.rs near line 107). The `Interval` impl
(`crates/editor-core/src/eval/mod.rs` near line 4050) and the dual and
`Sym` impls (eval/mod.rs near lines 4089 and 4129) read a point
enclosure.

Call sites (grep `exactly_zero()` in `crates/editor-core/src`):
- `mate/value.rs` `coordinates` (near line 836): **used as a singularity
  guard** before dividing by a Gram determinant. At `f64` it never
  fires, so an exact-zero determinant divides
  (`a-gestures-read-back-divides-by-a-gram-determinant-that-rounds-to-zero`).
  This is the misuse. Since PR 8009 its one caller is `read_back` at
  `f64`, so the guard is dead for every caller.
- `mate/value.rs` `turn_to` (near line 2072): skips undoing a measured
  spin that is exactly zero. A tightening, as documented; at `f64` the
  undo of an exact 0 is exact anyway. Fine.
- `mate/solve.rs` `box_atan2` (near line 149): a box-lane door; the
  `f64` lane never calls it (its `atan2` is the platform's, solve.rs
  near line 177). Fine.
- `mate/solve.rs` `on_an_axis` (near line 438): a non-issue at `f64`.
  An `f64` unit vector with two exact zeros already normalises to ±1,
  and `Chart::on_axes` is consulted only under `spins_by_frames()`,
  which is false at `f64`.

So the misuse is the one guard in `coordinates`. The fix goes with the
read-back's: a solve that does not divide by a determinant it cannot
test. The doc on `exactly_zero` can then say no caller relies on it as a
guard.

## Closed

Closed by PR 8876 (`msolve/the-read-back-solves-on-the-directions`). The
one misuse, the guard in `mate/value.rs` `coordinates`, is gone: the
read-back now solves on the slides' dual basis across the mated
direction, dividing by the determinant `independent` decides nonzero, and
`read_back` decides `independent` before it solves. The other call sites
(`turn_to`, `box_atan2`, `on_an_axis`) are tightenings, as this row found,
and `SolveScalar::exactly_zero`'s doc in `mate/solve.rs` already says it
asks no predicate and skips none; no caller now uses it as a guard.
