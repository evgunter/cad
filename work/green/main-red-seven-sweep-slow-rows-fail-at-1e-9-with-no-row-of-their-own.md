---
id: main-red-seven-sweep-slow-rows-fail-at-1e-9-with-no-row-of-their-own
kind: issue
title: main-red: seven slow rows of sweep fail at ε 1e-9 on main 2929bc5b02 with no row of their own
status: open
opened: 2026-12-29
priority: P1
---

Seven slow rows of sweep's `all` fail at ε 1e-9 on main `2929bc5b02`, each run there alone. No bisection, and
nothing was traced.

- `screw_walls_turned_and_bored::a_cylinder_and_a_thread_agree_either_way_round`,
  `threads_of_coarse_iso_sizes_are_cut` and `threads_of_fine_iso_sizes_are_cut`: the cut thread is refused as not
  a finished body, since "the kernel cannot yet measure a face of this kind".
- `an_arc_extrudes_along_any_lean::a_slight_lean_builds_and_keeps_its_smooth_joints`: the obround along
  `(5e-10, 0, 1)` has 0 smooth joints and 4 others, where it wants 4 and 0.
- `a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres`: the lantern
  has one finding, "an edge's stored curve does not certify against its faces", where it wants none.
- `a_questions_refinement_is_the_same_on_a_large_body::a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one`:
  "the small column is refined with the fixed work 120000: 5590".
- `band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`: on the grid at
  `Interval`, the fillet escalates `BlendDecision::FaceTrims` at the chain. The open row
  `work/pcert/the-mirror-of-a-filleted-pocket-off-the-grid-escalates-its-rows-envelopes-at-1e-12.md` names this row
  for another refusal, at ε 1e-12.

## Three of the seven (2026-12-30, GREEN lane A)

On main `ead2af0cdc1`, each run alone:

- `an_arc_extrudes_along_any_lean::a_slight_lean_builds_and_keeps_its_smooth_joints` passes
  at every ε, since RESTFRONT's PR 12239.
- `a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres`
  passes at every ε, since RESTFRONT's PR 12206.
- `a_questions_refinement_is_the_same_on_a_large_body::a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one`
  turned at CANAL's PR 10641, and is pinned on
  `work/canal/a-questions-small-column-meets-its-resolution-on-a-fraction-of-the-fixed-work-since-pr-10641.md`.

