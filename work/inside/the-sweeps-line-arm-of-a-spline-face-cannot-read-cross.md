---
id: the-sweeps-line-arm-of-a-spline-face-cannot-read-cross
kind: issue
title: The sweep's line arm of a spline face cannot read cross: an end on the face refuses, and a stored crossing has no chart point
status: open
opened: 2026-12-02
priority: P2
cost: H
---


Found by GERM U4d (PR 8019). `docs/GERM-CROSSING-U4-SPEC.md` §U4d has
`reduce::spline_interior`, for a line span, read `curve_face::cross` and
the face reading in place of `AtRestPolicy::spline_chart_meetings`
(`spline_face::isolate` and `settle`). U4d built that reading and
measured it against `boolean::reduce::spline_face_rows`; it does not
land, and the line span stays on `spline_chart_meetings`. Three rows
green on main go red, and each needs a rule the spec does not give.

## What

1. **An end of the line on the face refuses.**
   `a_vertex_placed_in_a_spline_face_records_its_chart_point`: a line
   whose end is `S(½, ½)`. `isolate` and `settle` report no meeting at
   an end, and `spline_interior` records the end. `line_patch`
   (`crates/geom-brep/src/curve_face/line_patch.rs`, `read`) cannot
   decide the cell that holds the end past the band
   (`spline_face_past_the_band`, in the gap), so `cross` answers a
   window reaching that end and the pair escalates
   `Crossing(OnEdge)`. A plane has `reduce::end_owned_tangencies` for
   the like case; a spline face has no rule that gives a window at an ON
   end to the end's vertex.
2. **A stored crossing has no chart point.**
   `a_pierce_at_a_spline_meeting_carries_its_chart_point`: the pierce's
   chart point must have `S(u, v)` within the band's zero of the pierce
   (`CurvedEvent::Pierce::chart`, read by the pierced face's lever).
   `line_patch`'s cell is as long as the band's escalation, so its
   middle stands about `1e-8` from the stored point. The storing door
   (`curve_face::StoresCrossing`) admits at a foot in space, and that
   foot may be another sheet's
   (`a_meeting_is_placed_on_the_sheet_it_was_found_on`), so it is not
   the chart point either. The door would have to hand back a chart
   point inside the proposal's cell.
3. **The face reading places by point in space.**
   `face_reading::face_crossings` places a crossing through
   `reduce::place_crossing`, the trim's reading of the point's foot. On
   a spline face a crossing is placed at the chart point it was found at
   (`spline_region::spline_chart_placement`), for the same sheet reason.
4. **The near-end refusals change.**
   `a_meeting_eps_from_a_boundary_edges_end_refuses_or_splits_at_its_parameter`:
   at a quarter of the band from the chord's end the old arm refuses
   `Unsettled::Floor` and the new one `Unsettled::Tangency`; the row
   pins the why by distance.

## What would close it

A rule for a window of `line_patch` that reaches an end read ON the
face; a chart point for a stored line × chart crossing, inside its
cell; the face reading placing a spline face's crossing at that chart
point. Then `spline_interior`'s line arm reads `cross`, and
`AtRestPolicy::spline_chart_meetings` is left to the conic and spline
spans (`cross-answers-a-spline-arm-with-a-whole-span-window`).

Signed: (GERM U4d implementer)

## 2026-12-21: what PR 9688 changed under item 1

SPLICE's `one-owner-of-an-end` (PR 9688) deletes `reduce::end_owned_tangencies`, the plane's rule item 1 points to. No reader now gives a window at an end to the end's vertex by its record. What an end owns is `cross`'s answer by the span's end rule (`Span::place_root`), and a vertex's record is only checked against it (`curve_face::ends_agree`). So item 1's rule cannot be a set-aside by the vertex's record. It has to be `line_patch` reading the end's meeting by the end rule (its chord or its run on the face), or the window refusing as it does today. Items 2 to 4 are unchanged.

- 2026-12-24 — P2, from P2, no cost: the band stands. The cost is H, since each of the rows that went red needs a rule the spec does not give.
