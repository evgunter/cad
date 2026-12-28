---
id: a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box
kind: issue
title: Where coordinates are typed in rounded, a corner that slides along its edge reads off its line by about twice the square of the box's half-width, so a dimension's box takes many leaves
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Two flush blocks turned by 0.3 rad, the turned coordinates typed as the numbers
they round to, one corner or the far side of the outer one sliding along its own
edge (the document of
`a-flush-union-turned-off-the-axes-certifies-over-no-box`, `ZZ_ROUND` in its
harness). Somebody who types the coordinates of a turned sketch has this.

**What happens.** The corners stand a rounding, about 1e-16 m, off one line. No
expression says that they are on it, so none is zero, and what is left is an
enclosure. At `f64` nothing is open at any member tried (five of each move). Over
the box, main `a052cc0092d`, ε 1e-9, the five moves:

| half-width | the largest `EdgePairPose::Offset` in one leaf, near side / far side | leaves |
|---|---|---|
| 1e-5 | none open | 2 certify all five moves |
| 1e-4 | 1.9e-8 m / 2.5e-8 m | 16 at most certify all five; one leaf does not |
| 1e-3 | 1.9e-6 m / 2.5e-6 m | 16 certify none; for the corner `(0, 0)` 64 do not and 128 do (124 s) |

The reading goes with the square of the box, at 1.9 to 2.5 times the half-width's,
so **leaves cure it**, and a leaf about eight times as wide is what 16 leaves need.
`EdgePairPose::StandsApart` and `OverlapRead::CutOrder` are open beside it, the
second for the undecided meeting's sake
(`a-window-at-an-edges-end-is-never-put-in-order-with-that-end.md`). At ±1e-5 in one
leaf it is `OverlapRead::CornerMeets` or `ContainRead::Edge`, at 1.02e-9 to 1.06e-9.
The other four moves were not run past 16 leaves at ±1e-3.

**It is not the coefficient cap.** On an older main (`99853dd0702`) a ring of 2048
bits in the retry changed nothing here.

**The next step**: find which expression of `Offset` keeps the square, the whole
line's (`one_line`, `crates/geom-brep/src/curve_pair/pose.rs`) or the offset at the
overlap's middle. Then a reading in which the second order cancels as the first does:
a centred form of the point and the line's direction together, or one factored so that
the slide along the wall drops out before it is enclosed, would leave the rounding.
Not tried.

**Done** when the corner `(0, 0)` certifies at ±1e-3 in 16 leaves.
