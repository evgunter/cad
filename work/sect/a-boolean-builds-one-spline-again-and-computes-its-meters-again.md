---
id: a-boolean-builds-one-spline-again-and-computes-its-meters-again
kind: issue
title: A ball × cylinder boolean builds the same spline carriers again, and each copy computes its speed meters again
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: sect/one-spline-built-once
---


Found by the `sect/projected-certificate-cost` lane (PR 10138,
2026-12-23). The counts are in
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`,
"counted again, and clones share their cells".

With PR 9707 in, ball ∪ rod computes a curve's meters 57 times for 29
distinct pairs of curve and meter. Clones share their meters, so the 28
repeats are curves built anew from the same numbers: each of the four
`Interval` carriers four times, and six of the ten `f64` carriers two or
three times. A compute is about 0.09 × 10⁹ instructions at `f64` and
0.16 × 10⁹ at `Interval`, so the repeats are about 3 × 10⁹ of the
operation's 30.5 × 10⁹, a tenth. Ball ∖ stub repeats 28 too (53 over 25).

Which doors rebuild the curves is not traced. That comes first: a rebuild
that nobody needs is dropped, and one that lifts or cuts a curve is asked
whether it can keep the original. A cache keyed by a curve's numbers is
not the aim.

It is P1 because it stands between
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
and its target. Trace it on `sect/certificate-over-a-span` (or on main
once that is in), which stops proving some edges again and may remove
part of these builds with it.
