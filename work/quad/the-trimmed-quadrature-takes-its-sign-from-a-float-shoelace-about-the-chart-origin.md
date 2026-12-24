---
id: the-trimmed-quadrature-takes-its-sign-from-a-float-shoelace-about-the-chart-origin
kind: issue
title: props::quad::trimmed takes the sign of its certified area from polygon_winding, an f64 shoelace summed about the chart origin and compared with zero
status: closed
closed: 2026-12-23
opened: 2026-12-14
priority: P3
cost: E
---


Found by a reviewer of TESSLANE's PR 8777 (2026-12-08), sweeping for the shape that PR fixes in `mesh`; read at the site by the TESSLANE orchestrator on main `a21071356c`. Not run: no body is known that reads the wrong sign here.

## What

`crates/geom-brep/src/props/quad/trimmed.rs`, `polygon_winding`: the chord polygon's shoelace, `Σ a.0·b.1 − b.0·a.1` over the cells, in plain `f64`, each term taken about the chart's origin. The trimmed quadrature reads only its sign, and only for the area: `let signed = if winding < 0.0 { -raw } else { raw };`, and `signed` is then widened into the certified area. (The flux is Green's own signed answer and does not read it.)

Each term is of the size of (distance from the chart origin)², while the sum is the polygon's area. For a thin trim region far from the origin of its chart the terms cancel to rounding, and the sum can land on the wrong side of zero or on zero (which this reads as positive). The area's enclosure is then centred on the wrong sign. Whether the pads that follow (lunes, vertices, sliver) happen to reach across zero on such a region is not traced; none of them is sized for the shoelace's rounding.

`mesh` had the same read (`shoelace2`, summed about the chart origin) decide a trim loop's orientation; there a retraced ring far up a chart read as wound. The row was `work/tesslane/shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation.md`.

## What closing it takes

Decide the sign with a read that cannot round across zero. PR 8777 adds one in this crate, `geom_brep::PolygonOrientation::of_polygon`: the sign of the exact area of an `f64` polygon, `None` where the area is exactly zero. Here the cells' corners are already `f64` pairs, so it applies as it stands; what a zero area should answer (a refusal, by this lane's own rule that what cannot be stood behind is refused) is this row's to say. A row that goes red on the old read wants a thin region placed far along its chart.

## Closed (2026-12-23, `sectarms/first-reading-unbudgeted`)

`polygon_winding` is gone. The sign is `trimmed.rs`'s `Winding`: the
images' signed chart area, enclosed in brackets about the polygon's
lowest point, with every lune and the closure counted. Where that does
not show a sign the area is read as `|signed|`, which holds it whichever
way the loop winds, so a zero area needs no refusal of its own.

`PolygonOrientation::of_polygon` was not used, because the polygon's
exact area is not the question: a review of PR 10039 found a face whose
first polygon folds over and lies clockwise around a counterclockwise
region, and its area settled on the negative. The rows are
`a_sliver_far_along_its_chart_winds_as_it_winds`,
`a_folded_polygon_turns_no_area_over` and
`folded_polygons_areas_are_held`.
