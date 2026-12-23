---
id: a-straight-edge-beside-a-spline-is-redrawn-from-its-two-ends
kind: issue
title: A straight edge beside a spline is redrawn from its two ends each time it is described
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Left by the unit that gives a straight edge the line it holds
([its row](a-straight-edges-line-is-redrawn-from-its-two-ends-each-time-it-is-described.md)).

**What is there.** `geom_brep::edge_line` keeps an edge's line where it can
show that the line lies within half the band's zero of both surfaces, at
every parameter that the edge's certificate reads. It reads each surface's
height in closed form (`curve_face::carrier_distance::height`). A spline
has none, and neither has a spindle's sheet, so beside one
`holding_spare` answers `None` and the edge is drawn as the chord of its
two vertices, each time it is described. A line whose ends alone were read
could miss a curved surface between them.

**What it costs.** At `f64` the direction turns by the vertices' rounding
over the edge's length at each description. Over a parameter box the
chord's direction is as wide as the ends' boxes over the edge's length. On
the plane edges of `kitchen_sink#v18` at `± 1e-4`, before that unit, an
edge 1.5 m long with ends worth 1e-4 held `[0.99993, 1.00007]` for a
component that is exactly one at every member, and a slant of `± 8e-5`.
An edge on a spline wall still pays that (the same arithmetic, not
measured on one).

**What would close it.** A bound on a held line's distance from a spline
along the edge, asked the way the edge's certificate asks it: by the
line's image on the wall, whose residual the certificate already bounds
at the same parameters.
