---
id: a-reversed-loops-line-directors-hold-a-negative-zero
kind: issue
title: A reversed loop's stored line directors hold −0.0 where the unreversed loop holds +0.0
status: open
opened: 2026-11-29
cost: E
priority: P3
---


Found by the review of BOXFINISH's signed-radius unit (PR 7686), while
tracing why a differential of validated profiles moved on every
clockwise-drawn case. It is on main and on that unit's head bit for
bit, so it is not that unit's.

`SegmentDirections::reversed` (`crates/profile/src/lib.rs`) negates a
recorded director. A director with a component of `+0.0` (a leg along
an axis) becomes one with `−0.0` when validation reverses a loop drawn
clockwise. Measured on a tangent-arc loop drawn clockwise
(`(0,0) → (2,0)`, a tangent arc to `(3,−1)`, lines to `(0,−2)` and
home): two of the canonical loop's line directors read `(−0.0, −1.0)`
and `(−1.0, −0.0)`, where the form validation minted from the points
before directions were recorded read `0.0` there.

A reader could branch on the sign of that zero: `atan2(−0.0, x < 0)`
is `−π` where `atan2(+0.0, x < 0)` is `+π`, `copysign` takes it, and a
reciprocal is `−∞`. None was found reading a director so today.

**The tests that say it is closed.**
- A loop drawn clockwise and the same loop drawn counterclockwise
  validate to canonical forms whose directors are equal bit for bit, or
  the row says why a signed zero in a director is unreadable.
