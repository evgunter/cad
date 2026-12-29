---
id: a-spline-charts-cells-are-cut-in-two-ways
kind: issue
title: A spline chart's cells are cut in two ways that round apart
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`crates/geom-brep/src/pcurve_cache/spline_incidence.rs` cuts a chart to its
Bézier cells twice: `Cut::of` refines the whole net by knot insertion, and
`Cell::of_chart` evaluates one cell's polar form
(`geom_core::spline::pieces::span_row`), for a wall of which a few cells
are wanted. The two are the same net and round apart in the last bit, so a
line that grazes a wall may be cut into 15 stretches one way and 14 the
other. A test that compares them needs a tolerance for that
(`crates/geom-brep/tests/a_line_meets_a_screws_wall_in_its_section.rs`,
`alongside`).

`Cut::of` could take each cell from `Cell::of_chart`. That moves the last
bit of every reader of a spline's cells, and its cost against the insertion
in place is not measured, so it is not done with the line's search.

**Done when** one of the two is left, or the reason for both is said at them.
