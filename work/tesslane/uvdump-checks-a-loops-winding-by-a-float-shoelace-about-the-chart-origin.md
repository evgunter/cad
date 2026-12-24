---
id: uvdump-checks-a-loops-winding-by-a-float-shoelace-about-the-chart-origin
kind: issue
title: The tour's uvdump checks a loop's winding by a float shoelace about the chart origin
status: open
opened: 2026-12-14
priority: P4
cost: E
---


Found by PR 8777's implementer and named again by its confirm review (S8). Off that unit.

`demos/tour/src/uvdump.rs:355` `signed_area` is a float shoelace about the chart origin, and `:457-458` reads its sign as the outer loop's winding: `let winding_ok = chart_jump > 1e-9 || (area > 0.0) == sense;`. That is the read PR 8777 retired from `mesh` (`geom_brep::PolygonOrientation::of_polygon` is the exact one): for a thin loop far up a chart the float sum can round to the wrong sign, and the dump would then report a winding finding on a face that has none, or miss one.

It is a demo's check, not the kernel's, so nothing downstream reads it. The fix is to read `PolygonOrientation::of_polygon(&rings[0])` against `PolygonOrientation::of_face(sense)`.

The same defect in `geom-brep`'s trimmed quadrature is `work/quad/the-trimmed-quadrature-takes-its-sign-from-a-float-shoelace-about-the-chart-origin.md`, and in STEP import `work/importgate/import-infers-the-outer-loop-from-a-sampled-polygon.md`.
