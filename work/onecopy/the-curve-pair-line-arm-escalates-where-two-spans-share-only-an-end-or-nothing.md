---
id: the-curve-pair-line-arm-escalates-where-two-spans-share-only-an-end-or-nothing
kind: issue
title: the curve-pair table's line arm escalates for lines whose spans share only an end, and for lines definitely apart
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-24
---

Found by the differential of census pass 5's line reading against
`geom_brep::curve_pair::meet` (branch `onecopy/census-line-pairs`, probe
commit `797e9c8fd9`). Measured on `8636efbd3`. In each class the census's
chain answers, exact arithmetic on the stored points agrees with it, and
the table escalates.

- **Two edges running on through a shared vertex** with a bend that rises
  about 1–10 ε over the spans, and two equal edges folded back with a
  rise of 12–15 ε: `EdgePairPose::Tilt` or `Offset`. 465 of 12 000 seeded
  shared-vertex draws. The spans' projections share only the vertex, so
  the pose cannot matter. In the suites, on pairs of one plane record:
  `split_through_an_apex::a_notch_floor_in_the_band_splits_sound`
  (`Tilt`), and at `Interval`
  `a_gather_carries_its_finished_members_verdicts::a_gather_under_a_boxed_turn_finishes_at_interval_where_a_finish_from_values_refuses`
  (`CarrierRead::Gap`). Both bodies finish today.
- **Two near-parallel lines 10–12.8 ε apart** with a slight tilt:
  `Unsettled` at `Offset`, or an escalation, for lines past the band
  over the whole of both spans.
- **An overlap whose longer span leaves the other by 1–20 ε**, and a
  collinear overlap 10–20 ε long: `Offset`, `CarrierRead::Gap` or
  `SpanRead::EndChord` where the chain reads the overlap. In the suites,
  on different records:
  `census::touch_beside_its_carrier_rows::a_posed_brick_a_zero_width_short_of_a_prisms_wall_is_read`.

All are loud. A valid body with such a corner, or with that overlap
recorded, would refuse if the census read its lines here.

**Direction, not decided.** Where the two projections overlap over no
positive length, answer from the ends alone, as the census's
`settle_in_band` does. The third class goes with
`the-curve-pair-line-arm-gives-a-run-along-a-short-span-to-its-end`.
