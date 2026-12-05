---
id: a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered
kind: issue
title: A thin lemon's spindle rectangles, sent to the chart lane, leave a chord segment no triangle covers
status: open
opened: 2026-12-05
priority: P1
cost: M
rides_with: rectangle-faces-move-to-the-chart-lane
---


Found by the rectangle-lane measurement (branch `tesslane/rectangle-measure`, base `dfa1b3c780`; the switch is `mesh::measure::rectangle_to_chart_lane`, which sends a face the route hands the curved lane to the chart lane instead). This does not happen on main, where these faces take the curved lane. It stands in the way of `rectangle-faces-move-to-the-chart-lane`.

**What happens.** `sweep`'s thin lemons are `the_football_revolves::a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound` and `a_thin_lemon_meshes_closed_wound_and_within_delta`: a spindle face of 16 triangles on the curved lane, with 3 boundary vertices. Sent to the chart lane, the run panics in the debug chord census (`mesh/src/tessellate.rs`, `unpaired_chord_segment`'s `debug_assert!`). The census message reads "chord segment Some((0, 2)) is an edge of 0 face triangles". It does so at every δ measured, from 2.8e-3 to 0.45 and at 1e9. Read at the raising site, the census counts the uses only. That `(0, 2)` is the face's chord between its two apex vertices, with nothing on either side of it, is what the count says. Why the chart lane emits no triangle along it is not measured.

Data: `measure/rectangle-lanes/data/sweep-modules.jsonl.gz` on that branch, rows `"kind":"face"` with `chart_refusal.variant == "panic"`.
