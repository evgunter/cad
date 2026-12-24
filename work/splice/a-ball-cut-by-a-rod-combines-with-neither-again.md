---
id: a-ball-cut-by-a-rod-combines-with-neither-again
kind: issue
title: A ball cut by an off-axis rod refuses every boolean with that ball or that rod: the result's fitted edge lies on the surface it is read against
status: dispatched
opened: 2026-12-24
priority: P0
cost: M
---

Filed by the `sectarms/germs-order-along-a-spline-edge` lane, which was
looking for a body whose join runs along a spline edge.

## What

A is a ball of radius 1 at the origin. B is a rod of radius 0.4 along
`z`, its axis at `x = 0.3`, from `z = -2` to `2`. All four of A ∖ B, B ∖ A,
A ∩ B and A ∪ B build. **Each then refuses every boolean tried with A, with
B or with another of the four**, though each is an ordinary body and an
operand of its own: `(A ∩ B) ∪ (A ∖ B)` is the ball.

| Operands tried | Refusal |
| --- | --- |
| A with B ∖ A or A ∩ B | `SplineCrossingUnsettled { why: Tangency }` |
| A with A ∖ B or A ∪ B | `SplineCrossingUnsettled { why: Meter { row: "geom_brep::CompositeRead::Posed" } }` |
| B with A ∖ B, B ∖ A or A ∪ B | `Tangency` |
| B with A ∩ B | `Meter` |
| two of the four | one or the other |

The same rod from `z = 0` to `2`, which leaves the ball at one end only,
refuses alike. Tried in release at the default ε (1e-9) on main at
`420743348`, by `topo::{union, subtract, intersect}` in both operand
orders. Each set was stopped at 60 s: 31 of the long rod's booleans and 42
of the half rod's had answered, all of them with these refusals. ε 1e-6
and 1e-12 are not tried.

## Why

Read from the refusal and the code, not followed in a run. The section of
the ball and the rod is a fitted spline edge, which the result keeps. It
lies on the ball and on the rod, so against either one the ring composite
(`geom_brep::curve_face::composite`) is zero within the band along the
whole edge. That is a covered edge and not a crossing, and the arm
answers it as a tangency, or before that as a meter it cannot pose. An
edge on a circle or a line has readings that say it lies in the face.

`a-loft-cut-in-two-does-not-unite-again` refuses in the same place, but
waits on whether two spline surfaces may be read as one. Here both
surfaces are analytic, and that question does not come up.

## Done when

The table's pairs build at 1e-6, 1e-9 and 1e-12, or have a row of their
own that says what stops them. `(A ∩ B) ∪ (A ∖ B)` has the ball's volume
and `(B ∖ A) ∪ (A ∩ B)` the rod's.

- 2026-12-24 — dispatched: SECTARMS builds it, PR 10706 (an edge of a glued face lies on its partner by the glue's record). What that PR leaves refusing stays on this row. (SPLICE orchestrator)
