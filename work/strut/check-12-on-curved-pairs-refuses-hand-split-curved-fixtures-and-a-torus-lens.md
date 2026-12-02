---
id: check-12-on-curved-pairs-refuses-hand-split-curved-fixtures-and-a-torus-lens
kind: issue
title: Check 12 read over curved pairs refuses hand-split curved fixtures, three import rows' files, and one door-built torus lens
status: open
opened: 2026-12-02
priority: P1
cost: M
---



Found by STRUT's U2 lane in PR 7941's review fix pass. MAJOR 1 made check 12 exactly what `merge_coplanar_faces` leaves: curved pairs are read by the merge's own test, and a continuing curved pair is reported where a trial merge glues it.

## A producer the merge at its door does not fix (stopped)

`sweep/tests/two_rims_review_probes.rs` `a_lens_inside_the_union_of_its_tori_is_never_read_on_it`: the revolve of a lens (two arcs of two circles) refuses at its own finish. Check 12 reports `MergeUndecidedAtRest` at both rims, `Escalated { NeighbourCoincidence }` from `carrier_torus_witness_straddle`, with margin enclosure `[1.1e-16, 0.8]`. The two torus walls are distinct, but the ladder's torus witness does not decide them so. The merge at the door refuses the same reading, so ending the door with a merge cannot fix it. Owed: a ladder reading that decides two clearly distinct tori distinct (the witness straddle's enclosure), or a ruling on what check 12 does with a curved pair the ladder leaves undecided.

## Hand-split curved fixtures (not resolved yet)

Each is a curved face split by hand along an edge, both pieces on one record facing one way, which the merge glues:

- the two-arc sphere (`common::latitude_seam::two_arc_sphere`): `revert_periodic_wrap::reverted_sphere_and_its_cavity_report_only_the_complement`, `self_intersection_proves_injectivity::a_two_arc_spheres_cavity_holds_across_its_poles`, `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form`, `shell9_probe::sphere_grafted_body_is_tier_3_valid_before_and_after_the_closing_mint_which_shell_runs`, `shell9_probe::sphere_reverted_cavity_re_certifies_and_the_grafted_loop_is_continuous`, `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates`;
- the two-arc lune with a hand-cut latitude (`latitude_on_partial_wall`): `torax_axial::torax_a_two_arc_lune_re_authors_its_equator_seam_and_hollows`, `self_intersection_proves_injectivity::a_lunes_cap_pushed_through_anothers_reads_violated`, and in the slow set, `a_ball_clear_of_the_lunes_posed_cavity_sphere_holds`, `a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated` and `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`;
- the split D-section (a half cylinder split in two): `seam_vertex_sites::one_quarter_arc_of_a_d_is_not_a_seam_vertex`, `shell_carries_records::shell_opens_lineage_reads_through_its_join`, `shell_curved_mouth::a_two_face_window_that_does_not_wrap_opens_to_a_ring`, and editor-core's `names::emit_shell::tests::{a_joined_edge_over_an_upstream_set_is_one_flat_set, a_joined_ring_arc_is_named_as_the_set_of_its_halves, a_rim_cut_at_three_points_joins_to_the_set_of_its_four_pieces}`.

The slow set beyond the rows above is not measured.

Owed: a disposition per row by its subject, as the planar fixtures row did (`tier-3-check-12-retires-the-premise-of-hand-split-planar-fixtures`). Many subjects are a one-surface vertex on a curved wall: `shell`'s carried arms, which no finished operand now carries. Those would be read at construction state through the direct door, with the `shell` half retired.

## Import rows whose files state a split curved face (not resolved yet)

Import now ends with the full merge, so a file's sphere split at its equator imports as what the merge leaves:

- `chart_singularity_vertex::every_chart_singularity_a_file_puts_in_a_face_imports_as_a_vertex_of_it`: `side_cut_equator_split.step` census now (2, 4, 4), was (3, 7, 6);
- `poles_inside_a_seam_region::{a_flipped_sphere_face_is_named_by_its_regions_side, the_cover_census_reads_a_seam_region_holding_a_wrap_tip, the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole}`: the same file, the rows read "the sphere's faces" and find none (not yet traced: a merged sphere face should still be a sphere);
- `s58_iso_rectangle::merge_coplanar_faces_no_longer_turns_an_exact_body_into_a_wrong_one`: its own merge finds nothing, because the import already fused the two cylindrical walls.
