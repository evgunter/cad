---
id: a-spline-walk-along-a-trim-close-by-spends-its-budget
kind: issue
title: An edge lying along a spline wall close past its trim refuses Spent though it meets no face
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
`SplineCrossingUnsettled { why: Spent }`.

## Measured

A square loft of half-widths 1, 1.4 and 1, cut at `x = 1.3 − d`, united
with the brick `x 0.3..1.3, y 0.5..2, z 0.5..1.5`, whose edge at
`(x, z) = (1.3, 0.5)` lies in the wall. ε 1e-9:

| d | |
|---|---|
| 30 and 300 ε | refuses `Floor`: a box at the walk's floor, about 1e-5 m, holds the trim |
| 3e4 ε (3e-5 m) | refuses `Spent` |
| 1e-3 m and more | builds, at its volume |

At 1.37e-12 the pose at 3e-5 m builds, in both orders, at its volume, since a
box is read along the one direction the edge and the wall stand apart in
(2026-12-29). At 1e-9 and 1e-6 it refuses as in the table. Why the coarser two
do not follow was not traced.

An edge that only crosses the wall there refuses `Floor` at 30 and 300 ε as
well (`an_edge_beside_the_trim_has_its_outcome` holds both), and builds from
3e4 ε. Between those it was not run: by the walk's floor it should build from
about 1e-5 m, so a cure for the edge along the wall has to be tried on the
one that crosses it too. The row
`a_brick_through_what_a_cut_took_from_a_loft::an_edge_along_a_trim_close_by_spends_the_budget`
pins the refusal.

## Who meets it

For the edge along the wall both have to hold, at ε 1e-9:

- an edge of the other part lies in the wall's own surface along a
  stretch, as a brick's does when it is made to the loft's width at a
  height;
- that edge runs along what is left of the wall, clear of it by some ten
  microns to somewhere under a millimetre, for its length (1.5 m here).
  The boxes it takes go as length over distance, so a run a tenth as long
  should reach ten times closer. Only 3e-5 m and 1e-3 m were run, so where
  between them it starts to build is not known.

A brick set flush on the cut face doesn't: its edges leave the trim at a
right angle. So it takes a slit that thin beside a long run, left on
purpose or by a slip of a dimension. Hence P2.

## Shape of a fix, unweighed

Read the edge against the face's boundary along its length instead of box
by box: it lies in the surface, so its image in the chart is one curve, and
that curve's distance from the trim decides it.
