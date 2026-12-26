---
id: a-spline-walls-second-order-jet-along-a-direction-is-read-in-the-touch-certificate-alone
kind: issue
title: A spline wall's height, slopes and bends along a direction over a rectangle are read in the touch certificate alone, and Surface::jet_along answers none for a spline
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 10998.

`geom::Surface::jet_along` (`crates/geom/src/surfaces/along.rs`) is the
place for a chart's first and second partials along a direction over a
rectangle, and its spline arm answers `None`.
`crates/geom-brep/src/wall_touch.rs` reads the same thing for itself
(`Net`, `Axis`, `Cell`, `Height::jet`): the height as a rational Bernstein
form for each knot cell, restricted to the rectangle, with the quotient rule
over its partials. `NurbsSurface::rect_jet` holds a third reading, of points
and first partials.

The certificate also cuts the cells down in place and reads corner values,
which `jet_along` has no door for, so this is no plain move. What would be
shared is the restriction and the quotient rule. It is worth doing when a
second reader wants a spline's second order over a rectangle: a touch along a
line and a spline face's bisector are two that are coming.
