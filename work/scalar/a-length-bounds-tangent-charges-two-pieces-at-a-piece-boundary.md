---
id: a-length-bounds-tangent-charges-two-pieces-at-a-piece-boundary
kind: issue
title: At a dual, a spline's length bound whose moving end lies on a piece boundary charges the speeds of both pieces
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the fix pass of `a-nets-speed-table-is-rebuilt-on-every-ask`
(2026-12-24), which corrected the same thing at a knot.

## What

`NurbsCurve3::length_upper_bound` (`crates/geom/src/curves/nurbs.rs`,
`let covered = …`) charges each piece its speed bound times
`covered.max(0)`. Where an end of the stretch lies exactly on the boundary
of two pieces, the piece past the end is covered by exactly zero. At a dual
over `f64` a tie in `max` keeps its first argument's tangent
(`KinkJacobian::max_kink`), here `covered`'s, which is the end's own. So
the tangent is the sum of the two pieces' speeds. The value is right.

At a knot the span past the end is no longer read, so the tangent there is
the inner side's speed alone
(`speeds::tests::a_length_bounds_tangent_at_a_knot_is_its_rate_into_the_stretch`).
Inside a span, at one of the 31 piece boundaries, it is still the sum. On
a rational cubic of 12 spans, with the end on the 16th of 32 boundaries:
tangent 1.7277, where the difference quotients are 0.8809 behind and
0.8468 ahead.

## A fix, and what it would move

`T::zero().max(covered)` keeps zero's tangent at the tie, and the value's
bits. It also moves the tangent of a stretch of no length: both ends at one
point inside a piece then read 0, where they read the speed times the
difference of the ends' rates. Which of the two is right there is the
question to settle first.
