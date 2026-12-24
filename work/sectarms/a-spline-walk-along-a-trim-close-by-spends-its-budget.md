---
id: a-spline-walk-along-a-trim-close-by-spends-its-budget
kind: issue
title: An edge lying along a spline wall close past its trim refuses Exhausted though it meets no face
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What

An edge that lies in a loft wall's surface, past what a cut left of the
wall, meets no face. The walk that looks for its meetings
(`geom_brep::curve_face::spline_face::isolate_on`) leaves out a box that is
wholly off the face, so far from the trim it settles in a few boxes. Close
to the trim a box has to be about as small as the distance to be off, and
the edge's length takes more of them than the walk's budget
(`geom_core::bisect::PIECE_BUDGET`): it refuses
`SplineCrossingUnsettled { why: Exhausted }`.

## Measured

A square loft of half-widths 1, 1.4 and 1, cut at `x = 1.3 − d`, united
with the brick `x 0.3..1.3, y 0.5..2, z 0.5..1.5`, whose edge at
`(x, z) = (1.3, 0.5)` lies in the wall. ε 1e-9:

| d | |
|---|---|
| 30 and 300 ε | refuses `Floor`: a box at the walk's floor, about 1e-5 m, holds the trim |
| 3e4 ε (3e-5 m) | refuses `Exhausted` |
| 1e-3 m and more | builds, at its volume |

An edge that only crosses the wall there builds from 3e4 ε. The row
`a_brick_through_what_a_cut_took_from_a_loft::an_edge_along_a_trim_close_by_spends_the_budget`
pins the refusal.

## Shape of a fix, unweighed

Read the edge against the face's boundary along its length instead of box
by box: it lies in the surface, so its image in the chart is one curve, and
that curve's distance from the trim decides it.
