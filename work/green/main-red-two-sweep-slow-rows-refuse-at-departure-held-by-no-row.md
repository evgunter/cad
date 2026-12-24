---
id: main-red-two-sweep-slow-rows-refuse-at-departure-held-by-no-row
kind: issue
title: Main red (slow set) at dbb37cda59: two sweep rows refuse at the Departure arm, held by no row (two tipped cones, a tied vertex at second order)
status: closed
opened: 2026-12-06
closed: 2026-12-24
---


Found by BOXFINISH's arc-turn fix pass (PR 8365) in a run of the whole
`profile` + `sweep` slow set, and confirmed red on clean main at
`dbb37cda59` with the same messages (`cargo nextest run -p sweep
--profile ci --ignore-default-filter --test all -E 'test(=<name>)'`,
ε unset, opt-level 1). No open row names either test (grepped `work/`
for each test's name).

1. `a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share_is_refused_within_a_few_splits`
   (`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`, line 657):
   "refused at Departure: Embedded".
2. `a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`
   (`crates/sweep/tests/a_tied_vertex_is_kept_as_a_fact.rs`, line 292):
   "plate ∪ cutter, as built, SolidKey(1v1): Refused(Uncertified { a:
   FaceKey(1v1), b: FaceKey(2v3), shared: Vertex(VertexKey(11v1)), arm:
   Departure })". The `ci` profile's own comment times this row at
   12.1 s and calls it a witness of the second-order arm.

Not traced: the merge that turned either red, and whether the two share
the Departure arm's cause.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-two-tipped-cones-cost-guard-row-reads-embedded`

Item 1 is EMBED's open row, which says the same of the same test. Item 2, the tied vertex, is EMBEDCORNER's settled question: `the-tied-vertex-arm-is-retired-for-the-carrier-outcome` closed on 2026-12-06 with the tie reading kept and extended (PR 8191).
