---
id: the-spline-sweeps-wider-readings-are-unrowed-and-two-readings-take-projected-alone
kind: issue
title: The spline image's widened readings leave residues: two line readings take a projected row alone, the vertex and plane corners admit spline rows no row reads, and the corner vertex concession levers past its rectangle
status: open
opened: 2026-12-09
priority: P3
cost: M
---


## Finding

Found by lane `embedsmooth/spline-image` (PR 8822's review, both
dual reviewers), sweeping what making `ChartCurve::is_enclosed_only`
admit general and fitted rows (`Form::Row`) widened in
`crates/topo/src/injective.rs`.

1. **Two readings still take a projected row alone.** The analytic
   arms of `reading_in`'s line reading (cylinder, cone, sphere) match
   `Pcurve::Projected` by name (`let projected = matches!(curve.row(),
   Pcurve::Projected(_))`), and `lens_reading` does the same, while the
   spline arm beside them asks `curve.is_enclosed_only()`. The two
   spellings name different sets, so unifying them is not a rename: it
   would admit general and fitted rows (and a spiric's cap image) on
   the analytic charts, whose argument (`leaves_line`'s rate on the held
   axis, `lens_leaves`'s second order) is made for any row read by its
   enclosures and rate boxes but has no row there.
2. **The vertex corner and the plane's line corner admit spline rows
   no row reads.** `vertex_corner_in` and `reading_in`'s plane arm
   (`plane_curve(..).filter(|h| h.harmonic().is_some() ||
   h.is_enclosed_only())`) took projected and spiric rows before; they
   now take general and fitted rows too. A general row does reach a
   plane or a cylinder chart: `PcurveCache::certify_general` takes any
   `Surface`, and a construction states one through
   `EdgeDescriptionSpec::chart_image` (`merge_faces`'s
   `fit_a_nurbs_quarter` states a general quarter circle on a plane).
   No row exercises either reading with one, convex or reflex.
3. **The corner vertex concession levers past its rectangle.**
   `on_vertex` bounds the metres between the other edge's end and the
   vertex by the chart speeds over `R`, which hold only along a chart
   segment inside `R`. The concession it grants lets that end lie past
   `R`'s side at the line by the gap itself, so the bound there is `R`'s
   carried over the gap, a second-order excess (the gap times the
   chart's second derivative) nothing bounds. Pre-existing, on every
   chart; stated at `on_vertex`.

## What closes it

Rows for 1 and 2 (a general row at a cylinder's ruling, at a plane's
line, and at a vertex the pair shares alone, each convex and reflex),
then either the analytic arms read `is_enclosed_only()` with those
rows green, or the vertex and plane corners narrow back to projected
rows. For 3, the speeds taken over `R` widened by the gap on the held
axis, or the bound argued second order.
