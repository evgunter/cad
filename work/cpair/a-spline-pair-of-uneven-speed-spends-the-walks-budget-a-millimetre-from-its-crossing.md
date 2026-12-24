---
id: a-spline-pair-of-uneven-speed-spends-the-walks-budget-a-millimetre-from-its-crossing
kind: issue
title: Two splines of uneven speed spend the walk's budget on pieces a millimetre long
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found on PR 10798 with its reviewer's probe: case `41 2745`, class
uneven-through (`CLASS=2 walk 4000 41` on branch `shell/review-10798-a`). It is
the one pair in 8,000 of that class that main `8bc90969ef` answers and the PR
refuses.

A quadratic whose speed runs from 4 to 58 and a quartic whose speed runs from
0.036 to 0.27 cross once, at a sine of 0.32. The walk spends its 4,096 pieces
at pieces of 0.6 to 1.3 mm, and refuses `Unsettled::Exhausted` with the
crossing found. The quartic's curvature bound is `1.4e4` per metre and the
quadratic's `|C″|` bound `5.9e3`, so neither reading in `pieces_apart` clears two
pieces of that size, and the floor to stop at is `1e-7` m. Main took nearly as
long over it (4.6 ms against 4.7), so I take it to have been close to its
budget too; its count was not read.

Tighter bounds over a piece shorter than a knot span would mend it: both are
read over whole knot spans.
