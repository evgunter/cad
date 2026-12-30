---
id: an-inversion-ending-on-a-crease-drops-the-foot-beside-it
kind: issue
title: NurbsSurface::invert_within settles the cell below a crease by a Newton run that ended on the crease, and says nothing of the nearer foot inside that cell
status: open
opened: 2026-12-29
priority: P2
cost: E
---

Found in the review of `perf/a-foot-on-a-cut-line-is-read-once` (the
daily speed-up). It is on main and older than that branch, which leaves
it as it is because a cure changes answers.

## What goes wrong

`invert_within` (`crates/geom/src/surfaces/inversion.rs`) settles a cell
where it is proved to hold one foot at most and Newton from its centre
lands in it. A chart value that is a knot is evaluated on the span
*above* the knot. So where the surface is only continuous across a knot
line, a run that ends exactly on the line reads the piece above, and may
find a foot there that is none of the piece below. The cell below the
line holds that chart point as its own edge, takes the run as its foot
and is settled. Its own foot, inside the cell, is never looked for, and
`unsettled` does not name it.

The module says that every foot in a cell proved above the floor is among
the feet, and this breaks it with nothing said.

## A wall that shows it

Degree 2 in u over `[0,0,0,.5,.5,1,1,1]`, degree 1 in v, the same profile
at y = 0 and y = 1:

| control | 0 | 1 | 2 (the crease) | 3 | 4 |
|---|---|---|---|---|---|
| x | -1 | -0.75 | 0 | 0.5 | 1 |
| z | 0 | 0.05 | 0 | 0 | 0 |

The point (0, 0.5, 0.25), radius 0.2625, a foot read as `Along::Free`
residuals of at most 1e-12. The answer is the crease alone, (0.5, 0.5) at
0.25, and `unsettled` is empty. The left piece passes nearer, at
u = 0.4945 and 0.24945 (read off the parabola by hand).

It is not rare on such walls: 17 of 324 in a small grid of this shape, and
985 of 40,000 random creased walls in the review's harness.

## Who reads it

Whoever takes the nearest of the feet, or their number, on a wall with a
crease. No wrong body has been traced to it.

## A fix

Settle a cell on a run only where the run was read on the cell's own
piece. A chart value that is the high end of the cell on a knot line the
surface is only continuous across, and is not the chart's own end, was
read on the next piece. The branch above has a reader that needs no run
at all: `feet_boxes` encloses where in a cell a foot can lie from the
cell's own net, clamped feet included, and could say whether the run's
foot is the cell's. Where it is not, cut the cell again. The cells cut
from it lie clear of the line, all but one, and find the foot inside. The
one that keeps the line goes down to the floor, where it is answered or
left unsettled as any cell there is. A foot that truly lies on the crease
from below has no reader of its own today: a projection run reads the
piece above, though `NurbsSurface::ders_beside` can read a named side.

Done when the wall above answers both feet, and the row
`a_foot_reached_on_a_crease_hides_none_beside_it` has its twin for a cell
that settles.
