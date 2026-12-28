---
id: an-endless-splines-seam-that-is-a-corner-is-no-legs-end
kind: issue
title: An endless spline whose seam is a corner is answered over in the band's gap, with a meeting that is not on the curve
status: closed
opened: 2026-12-27
closed: 2026-12-28
priority: P1
cost: M
pr: 11931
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

## Closed (2026-12-27)

The seam of an endless clamped spline is a crease of the walk's always (`walk::Read::seam`), with no question about
smoothness: it is a knot of full multiplicity, and such a knot is a crease wherever else it lies. A closed spline that
does run on has a carrier of its own (`Curve3::Periodic`), and is read as before. Held by `joint_rows`:
`a_corner_at_an_endless_splines_seam_is_not_answered_over`, `a_corner_at_an_endless_splines_seam_that_clears_the_band_is_no_meeting`
and `a_meeting_beside_an_endless_splines_seam_is_on_the_spline`. The first and the last are red without it.

**Whether a body reaches it.** None that a test builds. With a panic wherever the walk reads such a span, and another
wherever `census::curved` finds an edge on a clamped spline closed on a conventional vertex, the fast rows of `topo`,
`sweep` and `step-import` pass (11,176), and with the first those of `editor-core` and `profile`. The one way in that the
code leaves open, read and not built, is a STEP file's edge that is a whole marched loop: `step-import`'s `opened` cuts
the loop at the edge's vertex into a clamped spline of one turn. It is smooth there.

**What it costs.** Read as a crease alone, a smooth seam lost every crossing within ten zeros of it. So the tangent's jump
is a term of the bound now (`walk::Read::turns_near`), with no question whether the seam is smooth. One rule serves the seam
and a full knot inside a spline. A line through a corner that is at the seam, which main answered by running on past it, now
refuses as it does at any other corner (`work/boxfinish/a-line-through-a-wide-corner-refuses.md`).
