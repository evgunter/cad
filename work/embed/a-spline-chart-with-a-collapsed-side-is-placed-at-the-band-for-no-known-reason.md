---
id: a-spline-chart-with-a-collapsed-side-is-placed-at-the-band-for-no-known-reason
kind: issue
title: A spline chart with a collapsed side is placed at the whole band, for no known reason
status: open
opened: 2026-12-23
priority: P4
cost: E
---

`chart_clearance` (`crates/topo/src/cell_region.rs`) lets a spline face's
station be placed by its chart point, off the trim by the door's rounding
alone, where every stop of the face carries a certified error. It leaves out
a chart with a collapsed side (`chart_singularity::singular_points`), whose
stations are placed at the whole band, so a cell or a head near a side of
such a face stays undecided inside the band.

**Nobody knows a reason for it.** The argument asks that each point of the
trim as read lie within some stop's error of that stop. A run of the trim
along the collapsed side is one point in space, the vertex there, and that
vertex's error is read over the box of its joint, which holds the run
(`spline_stops::vertex_errors`). The condition was carried over from the
band's own rule and kept out of caution. With it taken out every row stays
green (2026-12-23, a local switch), but no row reads a cell or a head on
such a face, so that shows little.

**What would settle it.** Either the argument written out for a face that
holds the collapsed point as a vertex, and for one that holds it inside,
with a row of each, and the condition removed; or a case where it fails, as
a row.

## Merged from `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe` (2026-12-24)

The placement at the band is `placed_at_the_band`
(`crates/topo/src/cell_region.rs`). No body is known to refuse for it. A
sphere, a ring torus and a cone are placed at their trims' error, pinned by
`a_face_is_placed_at_its_trims_error_whatever_its_charts_singular_points`.
