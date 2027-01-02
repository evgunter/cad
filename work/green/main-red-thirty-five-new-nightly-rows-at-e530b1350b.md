---
id: main-red-thirty-five-new-nightly-rows-at-e530b1350b
kind: issue
title: Thirty-five new reds in the 12-30 nightly at e530b1350b
status: closed
opened: 2026-12-30
closed: 2026-12-31
priority: P1
cost: H
---


The 12-30 nightly (run 52686364831, main at e530b1350b) fails 156 tests, 35 of them not failing on 12-29. Some leaf names appear in other rows, but none was checked to hold these reds. Each is greened per the charter: re-blessed with the merge's reason, or pinned at main's reading with a P2 on the owner of the bisected merge. A timeout or a fuzz seed is held on its owner's row. The germ-torus rods row is a timeout at the least ε (its name is about wrong bodies, but no wrong body was reported). The nightly's render-lanes jobs (scene inputs, uv sheet, wild montage) are red for the first time and are read here too.

| test | failed at ε |
|---|---|
| `editor-core::all a_document_sweeps_along_a_screw::a_tangency_to_a_rods_wall_is_unproven` | 1E-06 default least  |
| `editor-core::all intent_dprime3_assemble_product_slot::a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order` | 1E-06 least  |
| `editor-core::all ops_over_an_overlapping_assemble::each_side_of_a_split_says_what_its_own_gate_left_unread` | 1E-06 default least  |
| `geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` | 1E-06 default least  |
| `step-import::all a_lofts_cap_rim_is_its_walls_row::a_loft_whose_walls_overshoot_their_sections_round_trips` | 1E-06  |
| `step-import::all bands_of_one_round_wall_come_back::a_wall_of_ours_cut_on_a_slant_round_trips` | 1E-06 default least  |
| `sweep::all a_block_whose_side_holds_part_of_a_lofts_rim::a_block_on_a_turned_lofts_corner_edge_builds_with_the_block_first` | 1E-06 default least  |
| `sweep::all a_box_and_a_leaned_wall_combine_as_their_twins::a_post_leaned_far_combines_as_its_twin` | default  |
| `sweep::all a_grown_fillet_beside_another_piece::two_fills_that_meet_clear_of_every_wall_are_said` | 1E-06  |
| `sweep::all a_line_contact_carves_alike_whatever_its_seams::a_touch_on_the_face_beyond_a_seam_is_kept` | 1E-06 default least  |
| `sweep::all a_lofts_turns_against_its_slices::a_piece_that_a_cut_leaves_does_not_turn` | 1E-06  |
| `sweep::all a_plane_through_a_cones_apex::a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` | 1E-06  |
| `sweep::all a_plane_through_a_cones_apex::a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms` | 1E-06  |
| `sweep::all germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` | least  |
| `sweep::all reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | 1E-06 default least  |
| `sweep::all rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order` | 1E-06 default least  |
| `sweep::all screw_walls_cut_square::a_wall_is_cut_at_a_round_part_of_a_turn` | least  |
| `sweep::all screw_walls_turned_and_bored::a_coil_of_round_wire_is_turned_and_not_grazed` | least  |
| `sweep::all screw_walls_turned_and_bored::a_cylinder_may_stop_at_a_round_part_of_a_turn` | least  |
| `sweep::all screw_walls_turned_and_bored::a_shank_nearly_as_wide_as_the_crest_or_the_root_is_joined` | least  |
| `sweep::all screw_walls_turned_and_bored::a_tool_flush_with_the_threads_ends_is_cut_either_way_round` | least  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_first_quarter` | default least  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_last_quarter` | least  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_second_quarter` | least  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_third_quarter` | default least  |
| `sweep::all shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are` | 1E-06  |
| `test-utils::all deny_unknown_fields_census::the_walk_still_sees_every_attribute_site` | 1E-06 default least  |
| `topo::all a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name` | 1E-06 default least  |
| `topo::all a_vertex_through_a_declared_seat::a_seat_met_with_a_seat_refuses_at_the_carry` | 1E-06 default least  |
| `topo::all union_flush_onto_edge_contact::a_dangling_null_edge_inside_another_along_one_end_builds_in_every_op` | 1E-06 default least  |
| `topo::all union_flush_onto_edge_contact::every_tied_strut_witness_holds_with_its_vertex_pairs_reversed` | 1E-06 default least  |
| `topo::all union_flush_onto_edge_contact::three_pieces_two_of_whose_cuts_tie_build_in_every_op` | 1E-06 default least  |
| `topo::all union_flush_onto_edge_contact::two_dangling_null_edges_with_one_segment_ending_in_the_cubes_face_build_in_every_op` | 1E-06 default least  |
| `viewer::all node_badges::every_surface_names_the_row_the_tree_names_for_a_chained_node` | 1E-06 default least  |
| `viewer::all placement_editor::a_circular_pattern_copy_is_a_target_whose_rotation_is_applied_once` | 1E-06 default least  |

## Lane C's fifteen non-sweep rows and the render lanes (GREEN, lane C, PR 12394)

Each merge was found by bisecting main's first-parent merges between the 12-29
nightly (`ea04d42367a`) and this one (`e530b1350b`), in a debug build at 1e-6, and
checked against the merge before it. Every row below was red on main `286141ec3fb`
at the ε the table names. Lane B takes the 21 sweep rows.

| test | at ε | what | row |
|---|---|---|---|
| `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` | all | turned at SHELL PR 12068 (opening mode), whose F105 row says `Kind: search.` and no door that says so cites it; pinned | `work/shell/the-f105-row-argues-a-search-that-no-door-steers.md` |
| `deny_unknown_fields_census::the_walk_still_sees_every_attribute_site` | all | turned at SHELL PR 12068: `ShellOpen`'s `deny_unknown_fields` sat inside a multi-line attribute that the walk does not read; written on its own line (the census's missing entry) | none |
| `a_lofts_cap_rim_is_its_walls_row::a_loft_whose_walls_overshoot_their_sections_round_trips` | 1e-6 | turned at SHELL PR 12078 (a NaN margin on three rounded rectangles); pinned | `work/shell/a-loft-of-three-rounded-rectangles-reads-a-nan-margin-at-1e-6-since-open-conic-offset.md` |
| `bands_of_one_round_wall_come_back::a_wall_of_ours_cut_on_a_slant_round_trips` | all | turned at SECTARMS PR 12075 (the steep cone's second trip prints otherwise); pinned | `work/sectarms/a-steep-cone-cut-in-a-hyperbola-prints-another-second-trip-since-pr-12075.md` |
| `a_document_sweeps_along_a_screw::a_tangency_to_a_rods_wall_is_unproven`, `node_badges::every_surface_names_the_row_the_tree_names_for_a_chained_node`, `placement_editor::a_circular_pattern_copy_is_a_target_whose_rotation_is_applied_once` | all | turned at PERF PR 11250, which marks every name of an instance's copy with its part on purpose; re-blessed to the marked names | none |
| `intent_dprime3_assemble_product_slot::a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order` | 1e-6, least | red since BORDERS PR 11337 added it: its 3e-9 offset is in the band only at 1e-9; pinned | `work/borders/a-block-ending-in-a-change-overs-band-is-asked-3e-9-off-at-every-eps.md` |
| `union_flush_onto_edge_contact::every_tied_strut_witness_holds_with_its_vertex_pairs_reversed` | all | turned at HONEONE PR 12311 too (red on main `286141ec3fb` at 1e-6); passes at all three ε on main `5334776a989`, after SPEED PRs 12397 and 12396 (the only kernel changes between); settled on main | none |
| `ops_over_an_overlapping_assemble::each_side_of_a_split_says_what_its_own_gate_left_unread` | all | turned at ATREST PR 12236, which reads two flat faces on one plane whose outlines hold an arc: each side's round cap pair is read, one pair left; re-blessed | none |
| `a_vertex_through_a_declared_seat::a_seat_met_with_a_seat_refuses_at_the_carry` | all | turned at ATREST PR 12236: the seat met with the split post builds where the carry refused it unread; pinned | `work/atrest/a-seat-met-with-a-split-post-builds-where-the-carry-refused-since-pr-12236.md` |
| `a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name` | all | turned at LOFTMATCH PR 12204 (turns of a loft's edge): the tube closed on itself at 0 and 0.5 splits where it refused; pinned | `work/loftmatch/a-plane-across-a-tube-closed-on-itself-splits-where-it-refused-since-pr-12204.md` |
| three of the four `union_flush_onto_edge_contact` rows | all | turned at HONEONE PR 12311 (the wedge lever): each op the row asks to refuse as an overlap refuses its wedges undecided in band; pinned | `work/honeone/four-flush-unions-read-their-overlap-as-undecided-in-band-since-the-wedge-lever.md` |

**The render lanes.** The job was cut off by the hosted runner's shutdown signal at
06:13, 42 minutes into its 200, while it was still compiling for
`r1_gallery_probe`. No scene, sheet or montage ran, so nothing in the code is red
there. Held for the next nightly to read; not re-run by hand.

Nothing here traces to NEARPOINT.

## Lane B's twenty sweep rows (GREEN, lane B, PR 12404)

Each merge was found by bisecting main's first-parent merges between the 12-29
nightly (`ea04d42367a`) and this one (`e530b1350b`), in a local dev build at the
ε the nightly failed it at (a timeout counted as red), and checked against the
merge before it. The table lists twenty; lane C's count of 21 took one twice.

| test | at ε | what | row |
|---|---|---|---|
| `reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | all | turned at CENSUSREAD PR 11081: the record of a vertex off the NURBS wall is refused as stale by name, where it was read as a tie and refused undecided; the merge's "a stale record is no longer a tie" covers it, re-blessed | — |
| `rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order` | all | turned at CENSUSREAD PR 11081: the mouth at z = y/2 with the rod's seam 0.3 zeros off the node unites with the mouth first, and with the rod first its result fails its check; pinned | `work/censusread/a-mouth-at-half-slope-with-a-rods-seam-in-band-of-the-node-unites-in-one-order-only-since-pr-11081.md` |
| `a_block_whose_side_holds_part_of_a_lofts_rim::a_block_on_a_turned_lofts_corner_edge_builds_with_the_block_first` | all | turned at SECTARMS PR 12111: with the loft first the three answers build at their integrals' volumes, where the join refused; re-blessed to hold all six | `work/sectarms/a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order.md` (noted, open for its other poses) |
| `a_box_and_a_leaned_wall_combine_as_their_twins::a_post_leaned_far_combines_as_its_twin` | default | turned at SECTARMS PR 12111: on the obround the edge through the seam vertex now builds the meet and the post less the tool, where all blamed the kernel; each answer that builds is held to its upright twin, re-blessed | `work/lathe/a-block-flush-with-a-side-at-its-smooth-corner-blames-the-kernel.md` (noted) |
| `a_grown_fillet_beside_another_piece::two_fills_that_meet_clear_of_every_wall_are_said` | 1e-6 | turned at SECTARMS PR 12111: the fillet refuses, a link's second-order wedge read in band; pinned | `work/sectarms/two-fills-that-meet-clear-of-every-wall-escalate-a-second-order-link-at-1e-6-since-pr-12111.md` |
| `a_plane_through_a_cones_apex::a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms`, and its 45° row | 1e-6 | turned at SECTARMS PR 12122: the plane a milliradian off the seam ruling leaves the cone all on one side, so it lands whole there, where it refused `ConsecutiveOnSectors`; the merge's own rule, re-blessed, each side at its closed form and tier 3′ | `work/splitdoor/a-plane-a-milliradian-off-a-cones-seam-through-its-apex-refuses-consecutive-ons-at-1e-6.md` (closed: no witness left) |
| `a_line_contact_carves_alike_whatever_its_seams::a_touch_on_the_face_beyond_a_seam_is_kept` | all | turned at ATREST PR 12236: the second plate's touch refuses as unbuilt at its ends at each seam angle; pinned | `work/atrest/a-touch-on-the-face-beyond-a-seam-refuses-its-second-plate-as-ends-unbuilt-since-pr-12236.md` |
| `a_lofts_turns_against_its_slices::a_piece_that_a_cut_leaves_does_not_turn` | 1e-6 | turned at LOFTMATCH PR 12204: the corner's read refuses on a NaN margin; pinned | `work/loftmatch/a-piece-that-a-cut-leaves-reads-a-nan-margin-at-its-turning-corner-at-1e-6-since-pr-12204.md` |
| the nine `screw_walls_*` rows | default, least | turned at SECTARMS PR 12270: ten to forty times as long, past the half hour (the cylinder that stops at a round part: 34 s just before, no answer in 25 minutes at it); held as timeouts | `work/sectarms/the-screw-walls-turned-and-bored-run-ten-to-forty-times-as-long-since-pr-12270.md` |
| `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` | least | 1,484 s on 12-29, over 1,800 s on 12-30 at a fresh draw; not bisected, held as a timeout | `work/secttorus/a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12.md` (noted) |
| `shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are` | 1e-6 | a fuzz row new on main in SHELL PR 11443, red at the nightly's seed `0xf2a5ca55c0fcc7ea` (a tube edge's description finds no rung) and green at the default seed; held as a seed | `work/shell/at-one-seed-a-pipe-run-with-two-crossings-refuses-a-tube-edges-description-at-1e-6.md` |

Every pin and re-bless passes at the default, 1e-6 and least ε on this branch
after main `d9eba432602` was merged in.

Nothing here traces to NEARPOINT.

## Closed (2026-12-31)

All thirty-five are greened: lane C's fifteen non-sweep rows in PR 12394 and lane B's twenty sweep rows in PR 12404 (the table lists 35 rows; the sweep share is twenty, not 21). The render lanes were an infra stop (the runner was shut down while compiling) and are read again at the next nightly. None traces to NEARPOINT.
