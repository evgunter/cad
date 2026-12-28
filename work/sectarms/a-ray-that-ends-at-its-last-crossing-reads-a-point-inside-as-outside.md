---
id: a-ray-that-ends-at-its-last-crossing-reads-a-point-inside-as-outside
kind: issue
title: point_in_solid reads a point inside a thin loft as outside: its ray ends at the body's farthest point, and the crossing there is dropped unread
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P0
cost: E
branch: sectarms/first-reading-unbudgeted
---

## What

`point_in_solid` casts a ray and reads each face over a run that ended at the
radius of the selection's ball about the point
(`crates/topo/src/solid_contain.rs`, `ray_crossings`). That radius is the exact
distance to the farthest point of the faces' nets, so where the ray points at
that point, the ray's end was its last crossing. A line through a corner or a
side of a spline patch is left unread there as a window, and the clip
(`crates/geom-brep/src/curve_face.rs`, `on_span`) drops a window that begins
within the band's zero of a span's end. The ray then crossed nothing, and the
point read `Out`.

## The case

A bar lofted at degree 1 through three pentagons `l` apart, `(x, 0)`,
`(x − d, ±l)`, `(−0.5, ±l)`, with `x = 1 − d`, `1`, `1 − d`. With `l = 0.01`,
`d = 1e-4` and with `l = 0.02`, `d = 4e-4`, `(0, 0, l)` and `(0.1, 0, l)` are
well inside and read `Out` at 1e-6, 1e-9 and 1.37e-12; at `l = 0.05`, at 1e-6
and 1e-9.

A ball of radius `0.3 l` about `(0, 0, 0.7 l)`, inside the bar, for the first
two, in either order:

| | at `bfbf289ab6` (12-25) | at `cf201157aa` (12-26) | is |
|---|---|---|---|
| the union | two overlapping solids | the bar | the bar |
| the bar less the ball | the bar | refused, `ResultInvalid` | the bar with a cavity |
| their meet | empty | the ball | the ball |

What between the two changed the union and the meet was not traced. The point
query is wrong at both. At the second, 112 poses of balls, boxes and wedges
inside the first two bars, at each of the three tolerances, gave no wrong body:
52 of each 112 refused the bar less the solid, and every other answer was right.

## The cure

A ray runs past the farthest point of its selection by twice the band's
escalation, so no crossing stands at its end.

## Its siblings

No other cast ends at a length read off the body and meets a line with a spline
patch:

- the side reader's aimed rays go through the same `ray_crossings`, and start a
  radius before the ball's near end;
- the runs `line_wall_roots` and `line_cone_roots` take lever their margins and
  drop no root; edges are met over twice the reach;
- a sketch's trace (`boolean/trace.rs`) does end at the face's reach, and
  refuses a spline carrier; every other arm's window is the escalation wider
  than its crossing, so one at an end stays;
- a loop's rays, in the plane or on a chart, and the profile's have no end;
- an edge's span ends at its own vertices, which are read for themselves.
