---
id: a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door
kind: unit
title: A stretch of a span near a face's boundary is read by the boundary pass and the placement door, the pass carrying each end meeting's stretch
status: parked
opened: 2026-11-30
priority: P0
cost: H
blocked_on: [one-end-rule-for-every-lane]
refs: [a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band, one-end-rule-for-every-lane]
---


Filed by the SPLICE orchestrator from the design fork "what a span end owns in the band's gap" (three designers, agreed; `[ev]` PR 7887). Parked on that PR's ruling and on `one-end-rule-for-every-lane`. This is the unit that closes `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` (klein walls 3/4 and sweep's rim-arc row).

## The final state (PR 7887, the designers' consolidated statement on branch `splice/fork-endgap-reports`)

1. **No exit certificate.** PR 7876 lands without one. Its in-walk ball settle stays.
2. **The boundary pass carries each end meeting's stretch.** `geom_brep::curve_face::read`/`located` return each meeting of a span with a boundary cell at a span end, together with its stretch: the longest run nowhere decided off the cell, as `curve_pair::meet` certifies it. `meet` exposes no such interval today (`Hit::End(SpanEnd)` carries none, measured 2026-11-30), so this is the one new piece of plumbing, in geom-brep.
3. **One reading of a stretch within the band of a face's carrier, against the trim**, beside `face_boundary`:
   - It cuts at the pass's meetings strictly inside.
   - A piece inside an end meeting's stretch is the end's, where that stretch holds no other meeting; a second meeting escalates, as in C5.
   - Every other piece is placed once by the placement door, at a point decided clear of every boundary curve.
   - A window the pass cannot read escalates as the pair reading's own refusal.

   `carrier_touch::off_face` and `face_reading`'s windows call it wherever the boundary reaches a cluster's ball. `lying_on` and `overlap::edge_witness` share it. The twin localizers become one; PR 7876 files that twin as SPLICE's `the-face-readings-window-localization-shares-the-off-face-readings-two-gaps`.
4. **The soundness step is written once**, beside `overlap`/`lying_on`: a point within the band of the carrier, and past the band from every boundary curve, keeps its side of the trim.

## Measured (2026-11-30, ε 1e-9, PR 7876's lane)

- **The sweep rim-arc seam (6v1 vs 3v1):** the pass reads one end meeting on a rim vertex, with no cut inside, and the run's middle is placed `Out`.
- **Klein seam 10v1 vs neck 4v1:** one end meeting on a vertex, with no cut inside, but the run's middle lands `OnEdge(14v1)`. So the placement point must be chosen clear of the boundary (point 3).

## Rows owed

- Both witnesses, re-pinned past this stop. The klein walls stop next at `GermFrameUnsupported { Cone, Nurbs }`, measured on the exit head.
- The designers' fixture rows on `splice/fork-endgap-3172`: a leaving and an entering span at the rim, a split-vertex rim, a grazing exit at slopes 1 to 1e-6, and a 3 nm stretch.
- The review's band probe (a crossing 0.5ε outside the rim, kept).

## What the end rule left for this unit (the `one-end-rule-for-every-lane` lane, 2026-11-30)

- **The rule's home is `geom_brep::curve_pair::Span::place_root`.** Its run is certified by the reader: `curve_face::carrier_distance::run_on` reads it on a plane, a sphere, a cylinder and a ring torus. A cone and a spline surface have no distance there, so no run is certified on them and a gap chord still refuses.
- **`cross` reads the run on the carrier, not on the face.** A meeting the rule gives an end by its run is `curve_face::OnSpan::Joined`, its run with it, a variant every reader of a meeting's place must match. `topo`'s `face_reading::face_crossings` takes it as the end vertex's only where no boundary member of the face reaches the ball about the run (`run_clear_of_boundary`). Where the boundary may reach it, it refuses the run as a limit (`RUN_ACROSS_THE_TRIM`, `SpanVerdict::Unsettled` at `wall_crossing`). That refusal is this unit's to lift: it is a stretch the boundary pass cuts.
- **One row moved from a pierce to that limit**: a line that starts on the sphere `25ε` outside a cap's rim and enters the ball `50ε` along, `25ε` inside it (`reduce::end_rule_rows::a_joined_run_the_faces_boundary_reaches_is_refused`). Main read the root inside the span and placed it in the face.
- **The sweep's other two readers of a trimmed face** apply the same guard or refuse, and are this unit's to lift with it: the spline count (`reduce::composite_count`: the guard, else `Unsettled::Tangency`) and the covered posture (`reduce::covered_posture`: the frontier, with no trim to read the run in). The planar lane reads `face_crossings` like the curved one (`reduce::span_verdict`).
- **The readers of `cross` that read no trim** take a joined end as any end: the split plane (`classify::edge_roots`, which holds it to that end's vertex's record), the region doors and the co-surface arm, `ring_path`, `trace` (the piece's end stands on the carrier), the bisector planes (`factored_crossing`), the census's point touch (the touch's own point, where it is decided inside the span), and the two ray readers (a graze).
- **Two readers of an end's stretch against a face's boundary keep instruments of their own**, found in the sweep and not touched: `reduce::junction_end_window` (its "Below `σ*`" paragraph gives a root of the spread within the band of the rim to the vertex's placement, by a concavity bound) and `rim_wedge`'s seam-cover candidates (a root not decided strictly inside an edge is read as its end; a candidate generator, never a verdict). The one stretch reading is where they would meet the rule.
