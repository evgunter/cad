---
id: import-infers-the-outer-loop-from-a-sampled-polygon
kind: issue
title: step-import's infer_outer picks a face's outer loop from sampled chart polygons: a wrong pick is silent, and a hole near an arc, a thin ring or the file's ring order can refuse a valid face
status: open
opened: 2026-10-30
priority: P3
cost: M
refs: [import-splits-a-foreign-face-or-edge-at-each-c0-knot]
---


(QUAD 6013 fix lane, the class sweep on PR 6013: a sampled selection that decides topology fails silently in the direction the rule forbids.)

`crates/step-import/src/entities.rs` `outer_bound_index` reads `ring_samples` (16 points per edge) into `chart::infer_outer` (`crates/step-import/src/chart.rs`), which unwraps the samples into a chart polygon, takes `metric_floor` over the polygon's own vertices as the factor that carries `ε_in` into chart units, and picks the ring whose polygon contains the others. All three are sample readings, not bounds:

- a trim that bulges between two samples changes the polygon's containment without the inference seeing it;
- `metric_floor` is the least metric at the samples, not a floor over the face, so `tol = ε_in / floor` can be too wide where the metric dips between samples.

What it decides is topology (which loop is the face's outer loop) where the file states none or states several. A wrong pick is not refused at the selection; whether the at-rest gate catches every wrong pick has not been checked. Owed: either certify the containment (an enclosure of each ring's chart image, as `knot_split::clear_of` does for the knot line) or show that the gate refuses each wrong pick, and pin it.

- 2026-11-02 — moved from FOREIGN to IMPORTGATE by `git mv` when FOREIGN merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and FOREIGN had fallen far under it).

## Merged from `infer-outer-reads-an-arcs-sag-off-a-sample-polygon` (2026-12-24)

Each candidate is tested with one probe per other ring (that ring's first chart sample) against the candidate's sample polygon. A probe between an arc and the polygon through its 16 samples reads Out, so no candidate holds every ring and a valid face refuses `NoUniqueOuter`. Read the probe against the candidate's own curves, or pick one off the sag. A minimal repro is a planar face whose hole's first sample lies in the sag of its outer arc.

## Merged from `the-ring-gap-reads-a-lower-estimate-as-zero` (2026-12-24)

The containment gap is `boundary_distance × floor`, the chart distance times the least metric, a lower estimate of the distance in space. A Zero reading of it becomes `RingsTouch`, which says the rings are one within the band, where a lower bound says only that they may be. Read the gap as an enclosure and decide Zero on its upper end, or word the refusal by what a lower bound shows.

## Merged from `infer-outer-refuses-or-passes-over-a-near-ring-by-the-order-the-file-states-its-rings` (2026-12-24)

A ring clear outside a candidate ends it (`contains_all = false; break`), and one touching its boundary refuses the file, so which is stated first decides between passing the candidate over and refusing. Read every ring before judging the candidate, or pin that no order changes the outcome. It takes a face of three bounds or more.

- 2026-12-24 (PR 10265): off a sphere only a bound that turns against every other is a candidate now, so with three bounds or more there is one, and no ring is a candidate at all. The order still decides which refusal the file gets where one ring is outside that candidate and another touches it.

## Merged from `step-import-reads-area-signs-raw-outside-decide` (2026-12-24)

The orientation check reads each polygon's shoelace area by its raw sign (`area == 0.0`, `is_sign_positive`), summed about the chart's origin, so a thin ring far along its chart can cancel to rounding and refuse a valid face as `OrientationContradicts`. `geom_brep::PolygonOrientation::of_polygon` (PR 8777) gives the exact sign.

## Two more files that it refuses (2027-01-02, PR 12431)

- **A hole close by a narrow cone's rim, where the cone is cut through its apex.** That bound is read along the cone's axis, at 256 samples to an edge. Half a cone of radius 0.25 and height 15 with a pocket 0.7 mm off its rim (12 µm, seen along the axis) refuses at `CAD_TOLERANCE_EPS=1e-6` where the file states no bound outer and begins the pocket at its second corner. Begun at its first it reads, and so does every beginning at 1e-9 and 1.37e-12, or with the pocket 1 mm off.
- **A bound with an edge trimmed out of a longer spline.** `ring_samples` walks the spline's whole domain, and the polygon runs off the bound. The review of PR 12431 restated the conic edges of 1,634 cone walls so, and the chart refused 53 of them. The reading along the axis takes each edge's own stretch (`geometry::taken`); PR 11562 does it for every edge.
