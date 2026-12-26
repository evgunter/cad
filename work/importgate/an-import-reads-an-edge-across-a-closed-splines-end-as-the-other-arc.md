---
id: an-import-reads-an-edge-across-a-closed-splines-end-as-the-other-arc
kind: issue
title: The import reads an edge that runs across a closed spline carrier's end as the arc it isn't, where it levers a vertex's graze
status: open
opened: 2026-12-24
priority: P3
---

Found by the reviewer of PR 10397 and read again there (2026-12-24).

`span_on` (`crates/step-import/src/build.rs`) takes the printed edge as a span
of the chosen carrier: between its ends' feet and, "where `carrier` repeats",
the arc of the two that holds the middle's foot. It asks `Curve3::period`,
which is `None` for every spline, a closed one too. So on a closed clamped
spline an edge that runs through the carrier's own end is read as the other
arc, though the middle's foot is computed and would show it. Posed: a unit
circle as a rational quadratic closed at parameter 0 and 1, the printed edge
the quarter arc from azimuth -45 to 45 degrees. The span read is the other
three quarters.

It is no wrong body. The span has one use, `rooted`'s, where it is the region
whose reach levers the sine of a graze at a vertex's root
(`topo::analytic_root`), so the reach is too long, up to the carrier's size
against the edge's. A longer reach can read a graze as a crossing, and the
vertex is then put at a root that is on both carriers and closer to a
tangency than the edge's own size would admit. Nothing else reads the span.
Not driven through a file.

## Done when

`span_on` reads a closed spline as repeating by its domain's length, or
answers `None` where the middle's foot is outside the span, with the pose
above as its row.
