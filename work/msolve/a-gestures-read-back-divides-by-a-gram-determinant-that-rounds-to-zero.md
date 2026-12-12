---
id: a-gestures-read-back-divides-by-a-gram-determinant-that-rounds-to-zero
kind: issue
title: A gesture's read-back solves the slides' Gram system and divides by its determinant, which can be exactly zero at f64, writing NaN values
status: review
opened: 2026-12-01
priority: P2
cost: E
branch: msolve/the-read-back-solves-on-the-directions
pr: 8876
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

`read_back` never reads slides along read directions (it answers `None`
for them), so a gesture's round trip reaches this solve only through
carried axes beside a copy direction that is not a source axis.
`part_left` of two target axes closes as that direction nears the plane.

**The defect is wider than a division by an exact zero.** Reviewer B on
PR 8009 probed it with a copy direction `(1, 1, s)` onto plane `z`,
carried `x` and `y` slides. The verdicts pass, and the round trip lands
off by:

| ε | s | round-trip error |
|---|---|---|
| 1e-9 | 1e-5 | 3.5e-7 |
| 1e-9 | 1e-6 | 4.9e-5 |
| 1e-9 | 1e-7 | 4e-3 |
| 1e-12 | 1e-8 | 0.29 |
| 1e-12 | 3e-9 to 1e-10 | writes `-inf` |

The normal equations square the conditioning (`1/s²`). So refusing at
`det == 0` is not a fix: the values are wrong long before the
determinant reaches zero.

The fix is a read-back that is conditioned like the placement. Solve
the 2×2 (or 3×3) system on the directions themselves, for example by
projecting onto the dual basis built with cross products in the plane
the mate leaves (`a = (t × u₂)·d / (u₁ × u₂)·d`), not on their Gram
matrix. That division is by `sin` of the angle, which the span or
independence verdict has already decided nonzero over its arm. Refuse
(answer `None`) exactly where that verdict would refuse.
