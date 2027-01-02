---
id: main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367
kind: issue
title: Fifty-six new reds in the 12-29 nightly at ea04d42367, and the teapot's volume outside its certified enclosure
status: closed
opened: 2026-12-29
closed: 2026-12-31
priority: P1
cost: H
---


The 12-29 nightly (run 52457101177, main at ea04d42367) fails 182 tests, 56 of them not failing on 12-28. Some leaf names appear in other rows, but none was checked to hold these reds. Each is greened per the charter: re-blessed with the merge's reason, or pinned at main's reading with a P2 on the owner of the bisected merge. A timeout or a fuzz seed is held on its owner's row.

**First:** the Python suite job is red for the first time (green on 12-28): `test_north_star.TestTeapot.test_the_spout_is_placed_and_the_handle_is_a_tube` (`crates/pncad-py/tests/test_north_star.py:3508`) reads the canal's V 1.159e-10 away where its certified enclosure allows 5.39e-18. A value outside its own certified enclosure may be a wrong answer, so it is not pinned until the cause is read; if the enclosure is wrong, the owner's row is P1.

| test | failed at ε |
|---|---|
| `editor-core::all a_pipe_unions_with_its_elbow::an_elbow_whose_neutral_point_sits_in_band_of_a_station_glues_a_junction` | 1E-06  |
| `editor-core::all a_ring_through_a_wall_unites_and_names::an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order` | 1E-06 default least  |
| `editor-core::all coincidence_door::a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn` | 1E-06 default least  |
| `editor-core::all seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests` | 1E-06 default least  |
| `editor-core::all seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests` | 1E-06 default least  |
| `geom-brep::all cone_pair_section::a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc` | 1E-06  |
| `geom-brep::all m5_pr7_ssi::a_curved_domes_level_loop_certifies_at_every_eps` | 1E-06 default least  |
| `geom-brep::all m5_pr7_ssi::a_curved_domes_oblique_arc_certifies_across_its_inflections` | 1E-06 default least  |
| `geom-brep::all m5_pr7_ssi::a_curved_domes_open_arc_certifies_on_few_knots` | 1E-06 default least  |
| `geom-brep::all m5_pr7_ssi::the_uncertified_door_refines_until_limbs_1_and_2_pass` | 1E-06 default least  |
| `geom-brep::all review_m5_pr7b_ssi::deviation2a_the_inflected_walls_fit_deviation_is_measured_without_the_ring` | default least  |
| `geom::all curves_elevation_conditioning::degree_eleven_elevates_within_its_measured_envelope` | least  |
| `geom::all curves_review_m5_pr4_adversarial::f3_solve_normal_matches_householder_qr` | least  |
| `mesh::all quadric_pair_sections::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders` | 1E-06  |
| `step-import::all a_pipe_is_cut_across_its_joint::an_elbow_is_cut_across_both_halves_of_its_joint` | 1E-06  |
| `step-import::all a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense` | default least  |
| `step-import::all rods_of_nearly_one_radius_read_back::rods_of_nearly_one_radius_read_back` | 1E-06 default  |
| `sweep::all a_ball_and_a_ring_cross_a_leaned_post::a_ring_combines_with_a_leaned_bore` | 1E-06 least  |
| `sweep::all a_ball_and_a_ring_cross_a_leaned_post::a_ring_combines_with_a_leaned_post` | 1E-06 least  |
| `sweep::all a_ball_on_a_round_lofts_axis_is_inside_it::a_ball_on_a_round_lofts_axis_is_inside_it` | 1E-06  |
| `sweep::all a_cut_body_answers_its_own_tool_again::a_torus_cut_by_a_rod` | least  |
| `sweep::all a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest` | least  |
| `sweep::all a_questions_refinement_is_the_same_on_a_large_body::a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one` | 1E-06 default least  |
| `sweep::all a_reach_holds_every_point_its_blend_changes::a_corner_of_three_planes` | default  |
| `sweep::all a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band` | least  |
| `sweep::all a_rod_crossing_a_cones_side_at_a_tangency::a_rod_near_the_generator_builds_in_every_order` | least  |
| `sweep::all a_rod_crossing_a_cones_side_at_a_tangency::a_thin_rod_beside_the_tangency_builds` | least  |
| `sweep::all a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres` | 1E-06 default least  |
| `sweep::all a_square_cornered_loft_is_read_at_its_corners::a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose` | 1E-06  |
| `sweep::all a_thin_plate_off_a_lofted_wall_settles_its_questions::a_thin_plate_inside_out_is_refused_by_its_volume` | least  |
| `sweep::all a_thin_plate_off_a_lofted_wall_settles_its_questions::a_thin_plate_wound_against_its_senses_is_refused` | least  |
| `sweep::all a_wall_over_wide_weights_is_read::a_block_apart_from_a_wall_of_wide_weights_holds_its_members` | least  |
| `sweep::all a_wall_over_wide_weights_is_read::a_void_beside_a_wall_of_wide_weights_holds_its_members` | least  |
| `sweep::all a_wall_over_wide_weights_is_read::a_volume_under_a_wall_of_wide_weights_holds_its_members` | least  |
| `sweep::all an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_a_hair_off_tangency_reads_no_side_inside_out` | least  |
| `sweep::all an_arc_extrudes_along_any_lean::a_slight_lean_builds_and_keeps_its_smooth_joints` | 1E-06 default least  |
| `sweep::all an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid::a_wedge_with_a_thin_rim_is_read_as_its_spheres` | least  |
| `sweep::all screw_walls_cut_square::a_plane_cuts_a_wall_at_any_height` | least  |
| `sweep::all screw_walls_cut_square::a_tap_a_die_a_bar_and_a_join_keep_their_screw` | least  |
| `sweep::all screw_walls_cut_square::twenty_turns_are_cut_at_any_angle_of_the_first_quarter` | 1E-06  |
| `sweep::all screw_walls_cut_square::twenty_turns_are_cut_at_any_angle_of_the_last_quarter` | 1E-06  |
| `sweep::all screw_walls_cut_square::twenty_turns_are_cut_at_any_angle_of_the_second_quarter` | 1E-06  |
| `sweep::all screw_walls_cut_square::twenty_turns_are_cut_at_any_angle_of_the_third_quarter` | 1E-06  |
| `sweep::all screw_walls_turned_and_bored::a_cylinder_and_a_thread_agree_either_way_round` | 1E-06 default least  |
| `sweep::all screw_walls_turned_and_bored::a_thread_is_turned_bored_and_joined_between_root_and_crest` | least  |
| `sweep::all screw_walls_turned_and_bored::threads_of_coarse_iso_sizes_are_cut` | default least  |
| `sweep::all screw_walls_turned_and_bored::threads_of_fine_iso_sizes_are_cut` | 1E-06 default least  |
| `sweep::all spline_subtract_intersect_census::a_brick_across_the_lofted_cylinders_wall::b_union_o` | 1E-06  |
| `sweep::all spline_subtract_intersect_census::a_rod_across_the_lofted_cylinders_wall::b_union_o` | 1E-06  |
| `sweep::all spline_subtract_intersect_census::a_rod_across_the_lofted_cylinders_wall::o_less_b` | 1E-06  |
| `sweep::all spline_subtract_intersect_census::a_rod_across_the_lofted_cylinders_wall::o_union_b` | 1E-06  |
| `sweep::all split_seam_vanishing_tilt::a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses` | least  |
| `topo::all a_band_cut_at_its_hole_alone::an_undecided_side_of_a_divided_ring_escalates_at_interval` | 1E-06 default least  |
| `topo::all a_face_across_its_walls_seam_is_embedded::a_solid_whose_wall_closes_is_embedded` | 1E-06 default  |
| `topo::all a_face_across_its_walls_seam_is_embedded::the_two_faces_of_one_wall_are_embedded_at_their_generators` | 1E-06 default  |
| `topo::all a_station_is_placed_on_its_own_sheet::a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded` | 1E-06 default least  |

## Lane A: the teapot and the 21 non-sweep rows (2026-12-30)

Bisected locally over main's merges from the 12-28 nightly `2d867c8eb8d`, each test
at an ε it failed at; the teapot with the extension built either side.

- **The teapot** (`test_north_star.py`): the volume is right and the test's oracle is
  loose. Since LATHE's PR 11816 the canal's pad is 5.4e-18 m³ and the straightened
  frustum stands 1.16e-10 m³ off; the reader before that PR, refined to 1e-9 m,
  brackets the same volume within 1.5e-10 and centres 6.7e-12 from today's. Pinned on
  `work/lathe/the-teapots-canal-volume-lies-off-the-straightened-frustum-by-more-than-its-pad.md` (P2).
- **Settled on main after the nightly:** editor-core's elbow and the seat7 and seat8
  digests (RESTFRONT's PR 12239, re-taken after PR 10868), its two stale pins
  (`a_ring_through_a_wall…` and `coincidence_door…`, BORDERS's PR 12161), topo's
  three seam rows (EMBEDGATE's PR 12123, after PR 10438 turned them), and topo's
  divided ring (SECTARMS's PR 12173, which re-states the row on the arrivals that
  read the side and checks both halves' volumes; PR 12090 had turned it).
- **Settled by a merge in the range:** mesh's ball against a donut, whose pin read
  "and it passed": the cut-in builds since SECT's PR 11224. Pin off, LATHE's row
  closed.
- **Pinned on their owners:** five geom-brep ssi fit rows and two step-import
  read-backs at SECT's PR 11224 (its own merge): the five on
  `work/ssi/main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224.md`
  (moved there from a duplicate SECT row), the two on
  `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`;
  the grazing cut end at 1e-6 at LATHE's PR 10976, judged sound afterwards and
  re-blessed (its newly carried pose carries the same arcs as at 1e-9; see
  `work/lathe/a-grazing-crossings-bite-reads-other-outcomes-at-1e-6-since-pr-10976.md`);
  the elbow cut by a drill at 1e-6 at SECTCONE's PR 12050, on
  `work/sectcone/an-elbow-cut-by-a-drill-refuses-its-slab-exit-at-1e-6-since-pr-12050.md`.
- **Fuzz seeds, held on CURVE:** geom's degree-eleven elevation on
  `work/curve/elevation-past-degree-ten-agrees-to-1e-11-with-no-bound.md` (raised to
  P2) and `f3_solve_normal_matches_householder_qr` on
  `work/curve/solve-normal-misses-householder-qr-by-8e-6-on-an-ill-conditioned-draw.md`.
  Both replay red at their seeds on main.

None traces to nearpoint. The 35 sweep rows went to the three lanes.

## Lane C's (GREEN lane C, PR 12339)

Each merge was found by bisecting main's first-parent merges between the 12-28
nightly (`2d867c8eb8d`) and the 12-29 one (`ea04d42367a`), in a release build. The
build carried only the test files these rows need. Lanes A and B took the other
rows of the 35 (their PRs 12376 and 12365).

| test | at ε | what | row |
|---|---|---|---|
| `a_ball_and_a_ring_cross_a_leaned_post::a_ring_combines_with_a_leaned_post`, `…_bore` | 1e-6, least | red since LATHE PR 10976 added them; pinned | `work/lathe/a-ring-across-a-leaned-wall-is-undecided-at-its-edge-at-1e-6-and-the-least-eps.md` |
| `a_rod_crossing_a_cones_side_at_a_tangency::a_thin_rod_beside_the_tangency_builds` | least | red since LATHE PR 10976 added it; pinned | `work/lathe/a-thin-rod-beside-a-cones-tangency-runs-out-of-ruling-cells-at-the-least-eps.md` |
| `a_rod_crossing_a_cones_side_at_a_tangency::a_rod_near_the_generator_builds_in_every_order` | least | turned at LATHE PR 10976; pinned | `work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md` |
| `a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band` | least | red since SECT PR 11224 rewrote it; pinned | `work/sect/the-rod-by-a-cones-base-rim-desyncs-its-join-at-the-least-eps-since-fitted-spans.md` |
| `a_cut_body_answers_its_own_tool_again::a_torus_cut_by_a_rod` | least | turned at SECT PR 11224; pinned | `work/sect/two-builds-at-the-least-eps-refuse-on-fitted-spans.md` (and GREEN's `main-red-a-torus-cut-by-a-rod-refuses-its-description-at-1-37e-12.md`) |
| `a_wall_over_wide_weights_is_read::a_block_apart_…`, `a_void_beside_…`, `a_volume_under_…` | least | turned at LATHE PR 11816, a looser bracket; pinned | `work/lathe/a-wall-of-wide-weights-reads-a-box-of-rounding-wider-than-its-members-since-whole-wall-volume.md` |
| `a_ball_on_a_round_lofts_axis_is_inside_it` | 1e-6 | measured within its bar since LATHE PR 11816; pin off | `work/lathe/the-ball-in-a-round-lofts-union-pad-is-over-its-flat-bar-at-1e-6.md`, closed |

## Lane B's eighteen sweep rows (GREEN, lane B, round 15, 2026-12-30)

The last eighteen sweep rows of the table, from `an_aimed_ray_from_far_reads_a_split_side_right` on, taken by lane B. Bisected locally over the 124 merges from the 12-28 nightly `2d867c8eb8d` to `ea04d42367`, each test at an ε it failed at (a run past 1500 s counted red).

- **The six `screw_walls` rows that refuse** (`a_plane_cuts_a_wall_at_any_height`, `a_tap_a_die_a_bar_and_a_join_keep_their_screw`, `a_cylinder_and_a_thread_agree_either_way_round`, `a_thread_is_turned_bored_and_joined_between_root_and_crest`, `threads_of_coarse_iso_sizes_are_cut`, `threads_of_fine_iso_sizes_are_cut`): turned at LATHE's PR 11775 (green at `11119de2ea3`). The cut screw wall's result refuses its volume on a stepped spline trim (`VolumeUncomputable`, `QuadratureUnsupported`). Three of them (the plane, the tap and the thread turned between root and crest, all at the least ε) were **settled** on main by PERF's PR 12337, which names them. The other three are **pinned** at the nightly's ε on `lathe/a-cut-screw-wall-refuses-its-volume-on-a-stepped-trim-and-twenty-turns-slow-past-half-an-hour-since-pr-11775` (P2).
- **The four `screw_walls_cut_square::twenty_turns_…` quarters** (1e-6): the same merge slowed them from about two minutes to past half an hour. A **timeout**, held on that LATHE row, not pinned.
- **The four `spline_subtract_intersect_census` rows on the lofted cylinder** (1e-6): their pins expect a bracket wider than the band, and it reads within. Turned at LATHE's PR 11816 (green at `4a5b8f49495`), whose body says an uncut lofted wall's pad falls from 7.8e-6 to 1.1e-13. **Re-blessed** on that reason: the four pins are off, and the results are measured as any other.
- **The two seam splits** (`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`, `a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses`, least): turned at EMBEDCORNER's PR 11495 (green at `8460d1c22c6`). Beside the ellipse's rounding, each side now reads a decided `EdgeIntoCornerUnparted … Cross` and `PinchCornerCrossed`. **Pinned** at the least ε on `embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495` (P2, from round 14).
- **`an_arc_extrudes_along_any_lean::a_slight_lean_builds_and_keeps_its_smooth_joints`** (every ε): turned at RESTFRONT's PR 10868 (green at `b547c719aa6`). **Settled** on main by RESTFRONT's PR 12239 (`eeb8d4c2ce5`, smooth joints kept; red at its first parent): it passes on `0d25d9b5b3d` at 1e-6 and the least ε.
- **`an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid::a_wedge_with_a_thin_rim_is_read_as_its_spheres`** (least): turned at EMBEDGATE's PR 10399 (green at `f5d966e9e8b`). **Settled** on main by EMBEDGATE's PR 12144 (`9dab2b32771`, stale pins at the least ε; red at its first parent): it passes on `0d25d9b5b3d`.

## Lane A: seven of the sweep rows (2026-12-30)

Each was run alone on main `ead2af0cdc1` at the ε it failed at.

- **Settled after the nightly:** `a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres`
  passes at all three since RESTFRONT's PR 12206, which closed
  `work/green/main-red-a-spheroid-lanterns-edge-does-not-certify.md`.
- **A fuzz seed, held on CANAL:** `a_reach_holds_every_point_its_blend_changes::a_corner_of_three_planes`
  was red at one draw (lane C found the seed), and still replays red at it on main. It
  passes on other draws, so it is held, not pinned, on
  `work/canal/a-corner-of-three-planes-reads-a-point-as-replaced-that-stays-on-its-support-at-one-seed.md`.
- **Already held:** the two `a_thin_plate_off_a_lofted_wall_settles_its_questions` rows were
  the nightly's half-hour timeouts at the least ε. Both turned slow at SECT's PR 11224,
  so their row moved from QUAD to SECT:
  `work/sect/two-thin-plate-rows-give-no-answer-in-two-hours-at-the-least-eps.md`.
- **Re-blessed:** `a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`
  at the least ε. Since SECT's PR 11224 (fitted spans) three runs that stopped at the wall
  meet their resolution (the flat wall's `prism ∪ ball` and `prism ∖ ball`, the flared
  wall's `ball ∖ prism`), each volume inside its bracket, so they leave `WALLED`.
- **Pinned at every ε, on CANAL:** `a_questions_refinement_is_the_same_on_a_large_body::a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one`
  turned at PR 10641's high-order rule. The small column meets its resolution on a
  twentieth of the fixed work or less, a sound answer to a question now too easy for it:
  `work/canal/a-questions-small-column-meets-its-resolution-on-a-fraction-of-the-fixed-work-since-pr-10641.md`.
  GREEN's row for it is closed.
- **Pinned at 1e-6, on EMBEDCORNER:** `a_square_cornered_loft_is_read_at_its_corners::a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose`
  has been red there since PR 11539 added it: 32 questions run out of their 65536 cell
  pairs, none reading `Crosses`:
  `work/embedcorner/a-square-cornered-loft-a-hundred-units-out-runs-out-of-cell-pairs-at-1e-6.md`.

None traces to nearpoint.

## Closed (2026-12-31)

All fifty-six and the teapot are greened: lane A's teapot and 21 non-sweep rows (PRs 12278, 12356, 12358), lane C's ten sweep rows (PR 12339), lane B's eighteen (PR 12365) and lane A's seven (PR 12376), each named above with what settled, held, re-blessed or pinned it. The teapot's volume is right and its test's oracle was loose (LATHE P2). None traces to NEARPOINT.
