---
id: main-red-three-spline-rim-rows-expect-the-refusal-before-incidence
kind: issue
title: Main red: three slow spline-rim rows of geom-brep read an incidence refusal where they expect another
status: open
opened: 2026-12-26
---

Three rows of `geom-brep`'s slow set fail on main at `9abba0351`, at the default
ε, and passed in the nightly of 2026-12-26 05:23 (run 51902506956):

- `pair_section::spline_implicit::rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`
- `pair_section::spline_implicit::rest_rows::the_stand_off_is_decided_on_the_runs_band`
- `pair_section::spline_implicit::rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side`

Each gets `Err(Incidence(IncidenceRefusal(..)))` where it expects another
answer. In the first two that is another refusal; in the third, 1.5 ε off at
lean 0.06, it is an escalation (`SplineChartRead::Foot`). The likely cause, not
bisected, is `d08c2c054ab` (PR 11579), which brought that refusal in after the
nightly. Found by `splinewall/seam-ring`, and reproduced with `crates/geom-brep`
as main has it.

## Done when

The third row's escalation is judged, the first two expect what is now right, and
all three pass.
