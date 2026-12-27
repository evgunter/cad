---
id: a-crossing-within-ten-zeros-of-a-smooth-full-knot-refuses
kind: issue
title: A crossing at a smooth spline's full knot refuses, since the walk reads every such knot, and a clamped loop's seam, as a corner
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [an-endless-splines-seam-that-is-a-corner-is-no-legs-end, a-right-restart-is-refused-beside-a-knot-the-carrier-may-crease-at]
---

Found by the unit that made an endless clamped spline's seam a leg's end.

## What is so

A knot of full multiplicity is a crease to `curve_pair::meet`'s walk (`Knots::crease_values`), whether or not the net
turns there. Over a run that holds one, `geom::carrier_speed::accel_hi_over` has no bound, so `walk::placed` proves no
closest pair and refuses on `PolishRead::Placed`.

**The pose**: a smooth closed cubic through eight points of an ellipse, a knot raised to full multiplicity (the curve is
the same), and a line that crosses it squarely there, or one zero off. Refused in both; without the raised knot it is
one meeting. Main refused it before PR 11867 as well (de161046d59).

**The seam of an endless clamped spline is such a knot.** A closed cubic interpolated through eight drawn points and
opened there, 6,000 readings against a line, half with the crossing beside the seam and half with the same loop opened
elsewhere, both orders, at `f64`:

| the line's lean to the loop | the crossing is off the seam by | refused at the seam | elsewhere |
|---|---|---|---|
| 1 rad | 0, 1 and 10 zeros | 568 of 568 | 0 |
| 1 rad | 1e3 and 1e6 zeros | 0 of 438 | 0 |
| 1e-2 | 0 to 1e3 zeros | 860 of 860 | 0 |
| 1e-2 | 1e6 zeros | 6 of 178 | 6 |
| 1e-4 | 0 to 1e3 zeros | 762 of 762 | 738 |
| 1e-4 | 1e6 zeros | 6 of 194 | 6 |

Each is a refusal and none a wrong answer. Before the seam was a crease the refusals there were those elsewhere, by
reading the first knot span's polynomial past its knot. The seam's lie on no body that a test builds; the interior
knot's may, wherever a spline is a chain of Bezier arcs.

Over a box of the line's place of ±1e-10 m, a crossing at 1.5 rad on the seam was answered in one leaf before the seam
was a crease, and is open in all eight of its eighths since (one pose, the line read first).

## The cure to try

The tangent's jump read at the knot, which is zero to its rounding where the net is smooth, beside the curvature of each
side: `Along::beside` and `polish::bound` then charge the turn over the arc and the jump, and a smooth knot costs
nothing. At a seam, the side past it is the loop a turn on. A corner that turns by a definite angle still refuses, or
answers where the other curve crosses both of its legs' tangents the same way.

**Closes when** the pose above is one meeting in both orders, at an interior knot and at an endless seam, and the rows
of `joint_rows` on corners in the band's gap still refuse.
