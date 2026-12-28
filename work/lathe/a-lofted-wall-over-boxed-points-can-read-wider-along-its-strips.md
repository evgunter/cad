---
id: a-lofted-wall-over-boxed-points-can-read-wider-along-its-strips
kind: issue
title: A lofted wall whose control points are boxes can read up to three times wider along its strips than in rounds
status: open
opened: 2026-12-27
priority: P2
cost: M
---


A wall that nothing has cut, and whose weights stand still along `v`, is
read once along its strips (`crates/geom-brep/src/props/quad/strip.rs`),
and that reading is its floor: no later round narrows it. Where the
control points are points it is as wide as its rounding. Where they are
boxes, a strip's coefficients bound each product over the whole span,
while the rounds read the product cell by cell at midpoints.

Measured in the review of PR 11816, over 24 random nets with boxed points:
6 read wider than in rounds, by 2.7 times at most (8.9e-5 against 3.3e-5).
Both bracket the flux.

No caller is known to reach it. A loft of arcs over a box or at a symbol
refuses first (`CarrierWeightNotAPoint`). A spline wall that is lifted or
boxed, with weights that are points, may.

What would close it: the rows' products taken about the span's middle, so
that a box enters each once; or both readings, and the narrower, where a
control point is a box.
