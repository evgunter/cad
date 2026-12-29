---
id: an-edge-inside-one-spline-wall-that-ends-on-a-crease-line-refuses
kind: issue
title: An edge between two faces of one spline wall refuses when it ends on a knot line of full multiplicity
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`geom_brep::one_smooth_line` asks a bound on how tightly the wall bends along the
edge's whole line, its ends included (`NurbsLane::bend_radius_beside`), and
there is none where a knot line of full multiplicity meets the line. An edge that stops
at such a line crosses no corner, and refuses all the same:
`LeverArm(Seam)`, margin `Invalid`.

The plainest pose: a closed spline wall with such a knot half way up, its faces
parted along that line too, so that the generator between two of them ends on
it, and a pocket away from it. By reading; not built or run. No door makes such
a body today that I know of: a loft states one wall between two sections that
meet at a corner.

What cures it: the bound read over the cells on the edge's own side of each
line that its end stands on.
