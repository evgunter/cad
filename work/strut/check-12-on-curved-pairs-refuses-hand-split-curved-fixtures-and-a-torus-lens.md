---
id: check-12-on-curved-pairs-refuses-hand-split-curved-fixtures-and-a-torus-lens
kind: issue
title: Check 12 read over curved pairs refuses hand-split curved fixtures, three import rows' files, and one door-built torus lens
status: closed
opened: 2026-12-02
priority: P1
cost: M
closed: 2026-12-02
pr: 7941
branch: strut/tier-3-checks-maximal-faces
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

## Resolved (2026-12-02, PR 7941's second fix pass, orchestrator's adjudication)

Key: (a) the fixture is rebuilt on a body valid at rest, (b) the row is tested at construction state where the door's contract takes it, (c) the row is retired with a reason. Check 12 is not weakened and no row is ignored.

**The torus lens (the stop).** Tori already have a structural rung (`geom_brep::tori_coincide`: centre, axis tilt levered at the larger major radius, major and minor radius), and it decides the lens's two tori apart by their rings, 2 against 2.8. The face-pair door then asks the faces for a witness that they part over their extent (`torus_pair_witnessed`), and that witness read only the faces' vertices, all on the two circles both tori share. Reading each face's boundary-edge midpoints as well, as SPLITDOOR's row asked, puts the seam meridians' midpoints 0.8 off the other ring. The lens finishes, `U ∪ L` and `U ∩ L` build at their closed forms, and the row pins it. The SPLITDOOR row is closed. Sphere, cylinder and cone pairs already had structural rungs (`carrier_eq::data_rungs`) and no witness.

**Two-arc sphere** (`common::latitude_seam::two_arc_sphere`):
- `revert_periodic_wrap::reverted_sphere_and_its_cavity_report_only_the_complement` → (b): `revert` takes construction state. It is read beside check 12 through `but_check_12`, on `split_cavity`.
- `self_intersection_proves_injectivity::a_two_arc_spheres_cavity_holds_across_its_poles` → (b): `injective` reads any body, on `split_cavity`.
- `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form` → (b) for the direct door (renamed `a_two_arc_sphere_cavity_is_at_its_closed_form`) and (c) for `shell`, whose operand, the hand-cut sphere, is not finished.
  - Corrected on the verification review: this row first said no finished operand carries a vertex whose only surface is a sphere. That is false. The merge records a period-closing run as skipped and check 12 lets it stand.
  - `seam-region/two_lunes.step` imports finished with sphere-only poles and hollows through `shell`. That is the new witness `step-import` `poles_inside_a_seam_region::a_ball_of_two_lunes_imports_finished_and_hollows`.
  - `seam-region/side_cut_meridian_split.step` imports finished with a sphere-only vertex on its equator (the sphere circle), but `shell` refuses that ball at its side cut's corner (`TogetherAxialCorner`). So the sphere-circle arm has no `shell` row, without being unreachable.
- `shell9_probe::sphere_reverted_cavity_re_certifies_and_the_grafted_loop_is_continuous` → (b): `revert` and `insert_voids` take construction state.
- `shell9_probe::sphere_grafted_body_is_tier_3_valid_before_and_after_the_closing_mint_which_shell_runs` → (b) for the graft and re-mint half (renamed `…_closing_mint`, its volume measured with the latitudes merged) and (c) for the comparison with `shell`'s own result, which takes a finished operand.
- `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates` → (c): an end-to-end row through `shell`, whose hand-cut operand cannot be finished. Its coverage of a sphere hollowed through `shell` from a consumer's seat moves to the import witness above (two lunes, f64; no door imports or builds them at `Interval`).

**Two-arc lune with a hand-cut latitude:**
- `torax_axial::torax_a_two_arc_lune_re_authors_its_equator_seam_and_hollows` → (c): its subject is `shell` re-authoring a same-surface latitude seam, and no finished operand carries one. The partial revolve now ends with the merge, which glues the cocircular arcs' walls.
- `self_intersection_proves_injectivity`'s lune hollows → (b). These are `a_lunes_cap_pushed_through_anothers_reads_violated`, `a_ball_clear_of_the_lunes_posed_cavity_sphere_holds`, `a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated`, `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`, `a_two_arc_lunes_hollow_holds_its_cavity_read_in_its_caps_poses`, the turned, moved and pose-count rows, and the rest of the hollow rows.
  - They read the hollow `shell` builds, assembled by hand at construction state (`common::latitude_seam::split_hollow`: the axial door's cavity, the void door with the reverted cavity's evidence, rows completed). `injective` reads any body.
- `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval` → (c), with the replacement pinned live (`the_revolve_built_lune_hollows_at_interval`): it pinned `shell`'s Interval refusal of the hand-seamed lune, which `shell` no longer takes. Measured on the way: the lune as the revolve now builds it (one sphere wall, no seam) hollows at Interval, so there is no refusal left to pin. The module docs now say the hollow rows read `f64` alone because their hollow is assembled from the `f64` axial door. The slow-set entry is removed.
- `a_two_arc_lune_turned_then_hollowed_holds` → (b), on `split_hollow` of the turned lune.

**Split D-section** (a half cylinder split along its middle ruling):
- `seam_vertex_sites::one_quarter_arc_of_a_d_is_not_a_seam_vertex` → (c): a co-surface seam at an open rim's station exists only on a hand-split wall. The file had no other row and is removed.
- `shell_carries_records::shell_opens_lineage_reads_through_its_join` → (c): `shell_open`'s merge of a window's faces of one record, and its join, have no finished input. The file is removed.
- `shell_curved_mouth::a_two_face_window_that_does_not_wrap_opens_to_a_ring` → (c), for the same reason. Its `split_d_section` helper is removed with it.
- editor-core `names::emit_shell::tests::{a_joined_ring_arc_is_named_as_the_set_of_its_halves, a_joined_edge_over_an_upstream_set_is_one_flat_set, a_rim_cut_at_three_points_joins_to_the_set_of_its_four_pieces}` → (c): they name the joins of that same unreachable window merge, and the test module, holding nothing else, is removed.
- The arms these rows reached are listed on GAUGE's `door-arms-only-a-hand-split-operand-reached`.

**Import rows:**
- `chart_singularity_vertex`: `side_cut_equator_split.step` now imports as (2, 4, 4), was (3, 7, 6). The merge glues the file's two sphere halves (one `MergedFaces` record, the equator killed) and the join takes two vertices. That is the census `occ/side_cut.step`, the same ball in one face, already pins. Re-baselined.
- `poles_inside_a_seam_region`: the rows found the sphere's faces as "the surface more than one face carries", which the merge changed. They are re-pointed to the faces on a sphere, the count read through the import's `MergedFaces` records. The equator file comes in one face and the meridian file in three, which the merge leaves (no record).
  - Flipped alone, each face is still named `CurvedSenseInverted`. Flipped whole, the pole names only faces of a region of several, since a one-face region holds both poles as vertices.
  - The over-cover row's pinned red now stops on the meridian file, whose census reads no over-cover either (MEASUREDOOR's defect). The equator file, one face now, is skipped. MEASUREDOOR's row is noted.
- `s58_iso_rectangle::merge_coplanar_faces_no_longer_turns_an_exact_body_into_a_wrong_one` → re-pointed through the import's records: two `MergedFaces` runs of three wall sub-faces each, and the merged body measures exactly.
