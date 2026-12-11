---
id: a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered
kind: issue
title: A thin lemon's spindle rectangles, sent to the chart lane, leave a chord segment no triangle covers
status: closed
opened: 2026-12-05
priority: P1
cost: M
rides_with: rectangle-faces-move-to-the-chart-lane
closed: 2026-12-06
---


Found by the rectangle-lane measurement (branch `tesslane/rectangle-measure`, base `dfa1b3c780`; the switch is `mesh::measure::rectangle_to_chart_lane`, which sends a face the route hands the curved lane to the chart lane instead). This does not happen on main, where these faces take the curved lane. It stands in the way of `rectangle-faces-move-to-the-chart-lane`.

**What happens.** `sweep`'s thin lemons are `the_football_revolves::a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound` and `a_thin_lemon_meshes_closed_wound_and_within_delta`: a spindle face of 16 triangles on the curved lane, with 3 boundary vertices. Sent to the chart lane, the run panics in the debug chord census (`mesh/src/tessellate.rs`, `unpaired_chord_segment`'s `debug_assert!`). The census message reads "chord segment Some((0, 2)) is an edge of 0 face triangles". It does so at every δ measured, from 2.8e-3 to 0.45 and at 1e9. Read at the raising site, the census counts the uses only. That `(0, 2)` is the face's chord between its two apex vertices, with nothing on either side of it, is what the count says. Why the chart lane emits no triangle along it is not measured.

Data: `measure/rectangle-lanes/data/sweep-modules.jsonl.gz` on that branch, rows `"kind":"face"` with `chart_refusal.variant == "panic"`.

- 2026-12-05 (second pass, `measure/rectangle-lanes/data/at-rest-probes.txt` @ `148358f8512`) — **the thin lemon is valid at rest**: `topo::validate`, `validate_closed` and `validate_geometric` all pass, and its spindle face's outer lift does not wind (`Deck (0, 0)`, harmonic rows). It is the one body the measurement found that is valid at rest, meshes on the curved lane (16 triangles) and fails on the chart lane, so it is a condition of `rectangle-faces-move-to-the-chart-lane`, whose acceptance line names it.
- **A reading to confirm, not measured.** The face is a strip whose three boundary points lie on one meridian. The curved lane floors such a strip at one row (`curved::meridian_rows`), since with no row no triangle has three distinct corners; `AnalyticRow::lattice_rows` has no such floor, so the lattice arm emits nothing. If that is the cause, the cure is the floor stated once in the chart table.
- 2026-12-05 (`tesslane/rectangle-measure` @ `d320a346190`, debug, δ ten times the lemon's height) — **the reading is measured.** The face's box is `u` in [0, 2π], `v` within ±0.004472, and its boundary is the same three vertex ids at `u` = 0 and at `u` = 2π: one meridian, seen at both ends of the chart. The span over the step ceils to 1, which gives no row, so the lattice is empty; every triangle of the triangulation then joins copies of one id and is dropped, and the chord between the two apex vertices gets no triangle. The curved lane floors that strip at one row (`curved::meridian_rows`). The cure is that floor, stated in the chart table.

- 2026-12-06 — **Closed by unit 6** (`rectangle-faces-move-to-the-chart-lane`, branch `tesslane/rectangle-faces`). The chart table states the floor (`chart_table::AnalyticRow::lattice_rows`' `one_meridian`: one row at the middle of the window on a strip whose boundary points all lie at one end of the box in `u` and the same points at both ends), read by the lattice arm (`trimmed::on_one_meridian`). Both thin lemons mesh at the curved lane's count at δ, 2δ and δ/2 (`sweep`'s `the_football_revolves` rows, the unit's census, whose numbers are in PR 8613).
