---
id: two-arcs-of-one-open-conic-are-two-splines
kind: issue
title: Two arcs of one open conic, in two faces of a cone's wall, are two splines
status: open
opened: 2026-12-26
priority: P2
---

A plane split chooses a wall's section once (`chord_join::CutWall`), an open
conic among them. But a chord of one is minted as a rational spline over its own
span (`chord_join::open_conic_arc`), and stated for itself. So where a parabola
or a hyperbola crosses a cone's seam, the arcs in the two faces are two
statements (`geom_brep::StatedCurve`), and a finish that joins them walks one
onto the other, which a wide box can leave undecided. An ellipse's arcs hold
one statement and join without a measurement.

Read, not run: no pose was looked for that joins two such arcs.

**What to build.** One statement for the branch, which every arc of it is a span
of, held with the wall's section.

**Done** when a cut whose open conic crosses a seam joins its two arcs by their
statement.
