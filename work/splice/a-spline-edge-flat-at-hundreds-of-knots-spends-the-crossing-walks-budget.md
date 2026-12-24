---
id: a-spline-edge-flat-at-hundreds-of-knots-spends-the-crossing-walks-budget
kind: issue
title: A spline edge flat at 400 of its knots spends the crossing walk's piece budget
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 10531 (2026-12-24).

A spline edge that is flat at 400 of its knots, read against a plane that
crosses it beside them, refuses `Unsettled::Exhausted`: the walk of
`geom_brep::curve_face::composite` halves toward each flat knot, and its
budget is 4,096 pieces past the knot spans it starts from
(`geom_core::bisect::PIECE_BUDGET`), whatever their number.

The refusal is typed, and no edge the kernel builds today is known to have
so many. Closing it means a budget that goes by the net's spans, or the
flat piece read by its bend and not halved to.
