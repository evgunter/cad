---
id: exactly-zero-guards-a-division-it-cannot-see-at-f64
kind: issue
title: exactly_zero is used as a singularity guard, though at f64 it is false by design
status: open
opened: 2026-12-01
priority: P3
cost: E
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
  This is the misuse.
- `mate/value.rs` `turn_to` (near line 2072): skips undoing a measured
  spin that is exactly zero. A tightening, as documented; at `f64` the
  undo of an exact 0 is exact anyway. Fine.
- `mate/solve.rs` `box_atan2` (near line 149): an exact-zero `y` over a
  positive `x` reads 0. A tightening for box lanes; at `f64`, `atan2`
  is exact there. Fine.
- `mate/solve.rs` `on_an_axis` (near line 438): reads a direction as an
  axis where two coordinates are exactly zero. At `f64` this never
  fires, so an `f64` direction exactly on an axis is not read as that
  axis by this door. Check whether that is intended. Its doc says
  "read exactly", which `f64` could do with `== 0.0`.

The fix for the guard is to test what `f64` can test (`== 0.0`, or
`zero_everywhere`, which reads an `f64` zero), or to make the doc say
which call sites may rely on it.
