---
id: a-gestures-read-back-divides-by-a-gram-determinant-that-rounds-to-zero
kind: issue
title: A gesture's read-back solves the slides' Gram system and divides by its determinant, which can be exactly zero at f64, writing NaN values
status: open
opened: 2026-12-01
priority: P2
cost: E
---


Found by `formwords/settle-by-the-sum`, which made the settle place by
the sum and so stopped it solving anything. `read_back`
(`crates/editor-core/src/mate/value.rs`, `pub fn read_back`, near
line 1008) still reads the slides as the coordinates of the copy's
translation along their directions through `coordinates` (value.rs,
`fn coordinates`, near line 830). That function solves the Gram system
and divides by its determinant (`(c·dots[0] − b·dots[1]) / det` and the
3×3 Cramer quotients).

Its only guard is `x.exactly_zero()` (value.rs near line 836). At `f64`
that is false by design (`SolveScalar::exactly_zero`,
`crates/editor-core/src/mate/solve.rs` near line 101: "never at `f64`").
Where the two headings are parallel to within rounding, the determinant
rounds to exactly 0 and the read gives `0/0` or `x/0`. That happens for
carried axes beside a mate whose direction is not a source axis, where
`part_left` of two target axes can be nearly parallel. The read writes
those NaN or infinite numbers into a gesture's values.

`read_back` is a true inverse, so it needs a solve. It should refuse
the read (answer `None` for the slides) where the system is singular,
decided on a quantity that is actually tested at `f64` (`det == 0.0`, or
a levered verdict), instead of dividing.
