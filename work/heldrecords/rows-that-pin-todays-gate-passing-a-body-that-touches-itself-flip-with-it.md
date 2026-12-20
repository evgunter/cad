---
id: rows-that-pin-todays-gate-passing-a-body-that-touches-itself-flip-with-it
kind: issue
title: Rows that pin today's gate finishing a body that touches itself unrecorded go red when the gate is flipped, and owe a rewrite with it
status: open
opened: 2026-12-07
priority: P2
cost: E
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

Rows that assert today's gate finishes a body touching itself with no
record go red under the flipped gate because the flip refuses the body,
which is what the flip is for. They are not kernel defects, and the
flip PR owes each a rewrite (to the refusal, or to the record a door
should have handed the body). Under variant (ii):

- hand-built fixtures finished bare:
  `crates/topo/tests/a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs`
  `the_keel_in_the_floor_refuses_at_tier_3_prime` (`:61`, `VertexOnEdge`),
  `crates/topo/tests/a_figure_eight_hole_cut_through_its_pinch.rs`
  (`:54`, `VertexVertex` at the pinch; the fixture has its own row,
  `the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record`);
- rows that say so in words:
  `crates/topo/tests/the_fin_crown_winds_as_a_solid.rs` (`:331`, "the
  at-rest gate passes the old crown, which runs no census");
  `crates/sweep/tests/a_record_no_lane_reads.rs`
  `a_false_record_no_lane_reads_and_no_axis_parts_is_still_held`
  (`:279`, "a false record is held");
  `crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`
  `a_chain_whose_legs_meet_refuses_at_its_finish` (`:328`, pinned to
  stop on "legs that meet do not finish: Ok(PathSwept", now refuses);
- a row pinning which finding a failing body is told:
  `crates/sweep/tests/self_intersection_proves_injectivity.rs`
  `a_body_that_does_not_pass_is_told_one_finding_or_another_and_never_that_it_holds`
  (1e-6: the finish now refuses it `VertexOnFace` first);
- a spine curled past a full turn, pinned to build a body that revisits
  itself: `crates/sweep/tests/bool6_per_slab_stacking.rs`
  `a_curl_past_a_full_turn_builds_a_spine_that_revisits_itself`
  (`:128`), `bool6_r2_probes::r2_a_spine_past_a_full_turn_builds_a_self_overlapping_body`,
  `bool6r1_probes::the_straddle_set_builds_and_the_sampling_wall_refuses`
  (`EdgeEdgeCross` 5v1/4v1). Whether the sweep records that touch or
  refuses is the sweep's call; the row pins neither.

## The spine past a full turn, flipped (2026-12-20, EMBEDGATE, PR NNNN)

These three rows are red on `embedgate/gate`, each for the same revisit:
- `bool6_per_slab_stacking`'s `a_curl_past_a_full_turn_builds_a_spine_that_revisits_itself`;
- `bool6_r2_probes::r2_a_spine_past_a_full_turn_builds_a_self_overlapping_body`;
- `bool6r1_probes::the_straddle_set_builds_and_the_sampling_wall_refuses`.

The loft's at-rest finish refuses them `SelfIntersecting`, both meetings
on the wall a whole turn of the spine apart (`Δv · curl` = 6.28 rad).
They are flipped on PR NNNN, along with the demo instance,
`demos/tour/tests/lily.rs`'s `the_spine_curl_wall_re_measured`.

This is a crossing a turn apart, not a touch: the section's material
overlaps itself, so refusing is the embedding contract and not the
sweep's choice to record a touch. The rest of this row is untouched and
stays HELDRECORDS'.

