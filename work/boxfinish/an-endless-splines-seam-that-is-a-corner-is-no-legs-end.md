---
id: an-endless-splines-seam-that-is-a-corner-is-no-legs-end
kind: issue
title: An endless spline whose seam is a corner is answered over in the band's gap, with a meeting that is not on the curve
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Found by the delta review of PR 11867 (2026-12-27). Main answers the same poses the same way (`5ad9b6fdee7`).

## What is so

A span with no ends (`Span::endless`, `crates/geom-brep/src/curve_pair/span.rs`) of a closed spline that turns a
corner at its seam is read by the walk as if it ran on smoothly there.

**The pose**: a closed triangle, degree 1 to 3, one corner 3 or 6 zeros off a line and at the spline's seam. `meet`
of the line and the endless triangle, in both orders, at ε 1e-9:

| the corner is | the span | readings | answered |
|---|---|---|---|
| at the seam | endless | 792 | 466, of which 68 with two meetings |
| at the seam | with its ends | | none: each refuses |
| elsewhere | either | | none: each refuses |

No member meets there, and none is clear: each reading ought to refuse. One answer names `On { t: -7.6e-8 }` on a
span of `(0, 3)`: a place on the polynomial of the first knot span carried past its knot, and not on the triangle.

**Why.** Nothing holds the walk's polish at the seam, and past it the spline's first or last polynomial runs on.
`Knots::crease_values` lists the interior knots alone, so the seam ends no leg (`walk::Leg`).

## The cure to try

The seam of an endless spline is a leg's end wherever the net does not run smoothly through it. The net says so:
the last leg of the control polygon and the first, by their directions, on both sides of a seam that is one point.
What is read past a smooth seam has to be the spline a turn on, and not its polynomial.

**Done when**

- the pose refuses in both orders, degree 1 to 3, as a row that is red today;
- no reading of an endless spline names a parameter off its curve;
- it is known whether a body reaches this: `crates/topo/src/census/curved.rs` reads an edge that is closed on a
  conventional vertex as endless, and the review did not show one with a corner there.
