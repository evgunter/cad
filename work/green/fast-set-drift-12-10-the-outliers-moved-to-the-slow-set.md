---
id: fast-set-drift-12-10-the-outliers-moved-to-the-slow-set
kind: issue
title: fast-set drift 12-10: the outliers moved to the slow set, read by inspection
status: review
opened: 2026-12-10
priority: P3
cost: M
branch: green/fast-set-drift-1210
refs: [the-germ-cone-section-rows-run-three-times-slower-than-on-11-22, the-gated-body-import-determinism-row-runs-twice-as-slow-as-on-11-22, a-blend-beside-another-solid-runs-twice-as-slow-as-on-11-22, the-az-stencil-tessellation-row-runs-twice-as-slow-as-on-11-22]
---

## Finding

The drift check's run 48491900934 (`fast-set-drift.yml`, main
`47fbdfc8`, 2026-12-10) named 92 fast-set tests at 0.25 s or more
alone: 63 on the kernel shard (its runner at 1.225x the median one)
and 29 on the app shard (1.290x). One was already in the slow set
(`editor-core::all m5_pr12_fillet_node::the_interval_lane_evaluates_the_fillet_green`,
added by PR 8868), and one no longer exists on main
(`sweep::all band_apart_partners_on_a_steep_ellipse::…_build_or_stop_where_expected`,
no `fn` of that name on main; PR 8886 added its file's
`…_build_at_the_closed_form` to the slow set). The other 90 move to the slow set in this row's PR, under
one comment block in `.config/nextest.toml` that cites the run. Their
alone times sum to 28.0 s.

Of the 90, 29 meet the screen this row was asked for (alone time
0.45 s or more, or a PR-run maximum more than 5x the PR-run median).
One more is added here because it grew as much as the worst of them
since 11-22 (`mesh::all issue111_az_needle::…`). Each was read by
inspection only: nothing was run.

### The 11-22 comparison

`docs/perf-data/fast-set-times/2026-11-22-gate-p90-over-0.3.tsv`
holds the PR-run medians of every fast-set test whose PR-run p90 was
over 0.3 s on 11-22. 58 of the 90 are in it. Their PR-run median grew
by a median of 1.32x since then. Every one grew by 1.57x or less except
three, at 2.08x, 2.23x and 2.27x. The `geom-core` rows grew by
0.97-1.00x, so the two readings are comparable. Four rows of
`germ_cone_section_rows` are not in the 11-22 file, so their p90 was
0.3 s or less then. They now read medians of 0.44-0.89 s.

| alone | PR median (range, runs) | max/median | 11-22 PR median | test |
|---|---|---|---|---|
| 0.607 s | 0.887 s (0.624-1.410, 160) | 2x | absent (p90 ≤ 0.3 s) | `sweep::all germ_cone_section_rows::the_preview_pairs_clear_with_the_sweeps_events` |
| 0.509 s | 0.715 s (0.526-26.861, 45) | 38x | 0.343 s (2.08x) | `step-import::all review_r1_tier_gate_probes::r1_import_is_deterministic_for_a_gated_body` |
| 0.508 s | 0.725 s (0.507-6.049, 163) | 8x | 0.320 s (2.27x) | `sweep::all blend_per_shell_carry::a_blend_beside_another_solid_builds_when_it_clears_it` |
| 0.462 s | 0.667 s (0.479-1.765, 163) | 3x | absent (p90 ≤ 0.3 s) | `sweep::all germ_cone_section_rows::an_oblique_rod_bites_one_loop_interior_to_both_faces` |
| 0.440 s | 0.749 s (0.479-0.961, 26) | 1x | 0.336 s (2.23x) | `mesh::all issue111_az_needle::survives_az_stencil_tessellates_watertight` |
| 0.389 s | 0.556 s (0.370-3.819, 214) | 7x | 0.378 s (1.47x) | `topo::all holes_meeting_at_a_vertex::the_plate_less_the_wedges_union_records_its_splits_per_cone` |
| 0.388 s | 0.517 s (0.327-4.241, 163) | 8x | absent (p90 ≤ 0.3 s) | `sweep::all reach_split_gate_azimuth::every_cut_into_a_partial_turn_sphere_face_refuses_at_the_gate` |
| 0.374 s | 0.519 s (0.361-4.613, 163) | 9x | 0.378 s (1.37x) | `sweep::all curved_coincident_fates::a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order` |
| 0.345 s | 0.479 s (0.319-61.522, 163) | 128x | 0.461 s (1.04x) | `sweep::all bisector_lane_stubs::a_slanted_stub_builds_every_operation_at_the_quadratures_intersection` |
| 0.337 s | 0.494 s (0.354-3.731, 23) | 8x | 0.359 s (1.38x) | `stl::all review_m2_pr7::the_acceptance_exports_parse_back_honestly_and_never_drift` |
| 0.328 s | 0.474 s (0.325-7.226, 163) | 15x | absent (p90 ≤ 0.3 s) | `sweep::all a_blend_leaves_a_smooth_edge_as_it_is::a_two_arc_bore_with_every_edge_requested_rounds_and_leaves_its_struts` |
| 0.326 s | 0.452 s (0.304-27.541, 163) | 61x | 0.378 s (1.20x) | `sweep::all germ_plane_torus_chord::a_bar_on_the_donuts_meridian_plane_builds_its_true_body` |
| 0.312 s | 0.407 s (0.301-2.451, 163) | 6x | 0.376 s (1.08x) | `sweep::all review_cleave_wrongarc::axis_parallel_cuts_left_to_the_book_rule_still_answer` |
| 0.299 s | 0.384 s (0.267-24.458, 163) | 64x | 0.316 s (1.22x) | `sweep::all pis_arc_capped_poses::every_tilted_cut_section_face_is_counter_clockwise` |
| 0.297 s | 0.434 s (0.295-4.025, 163) | 9x | absent (p90 ≤ 0.3 s) | `sweep::all blend_per_shell_carry::a_carried_shell_is_byte_identical_down_to_its_pcurves` |
| 0.296 s | 0.417 s (0.306-9.326, 45) | 22x | 0.393 s (1.06x) | `step-import::all probe_vol::measured_relative_volume_agreement` |
| 0.296 s | 0.397 s (0.264-2.473, 163) | 6x | 0.361 s (1.10x) | `sweep::all curved_coincident_fates::a_rod_at_a_box_edge_borders_alike_in_either_order` |
| 0.291 s | 0.418 s (0.297-8.252, 163) | 20x | absent (p90 ≤ 0.3 s) | `sweep::all review_fillet_e2_probes::a_ring_of_arcs_of_two_circles_is_metered_arc_by_arc` |
| 0.289 s | 0.384 s (0.272-9.297, 163) | 24x | 0.344 s (1.12x) | `sweep::all pis_cut_cavity::every_section_face_passes_check_6` |
| 0.282 s | 0.409 s (0.281-3.181, 163) | 8x | absent (p90 ≤ 0.3 s) | `sweep::all review_blend3_r1_probes::r1_one_fillet_request_carries_both_convexity_signs` |
| 0.276 s | 0.389 s (0.259-1.988, 163) | 5x | 0.361 s (1.08x) | `sweep::all a_plane_across_a_one_face_wall::a_one_site_loop_beside_matched_ones` |
| 0.270 s | 0.374 s (0.246-13.696, 163) | 37x | 0.367 s (1.02x) | `sweep::all germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body` |
| 0.266 s | 0.363 s (0.252-3.162, 163) | 9x | 0.300 s (1.21x) | `sweep::all rehome_rings_lune::a_boolean_carries_a_lune_bore_with_its_half` |
| 0.266 s | 0.377 s (0.264-6.660, 163) | 18x | 0.371 s (1.02x) | `sweep::all split_across_a_revolve_seam::a_counterbore_and_a_cone_socket_split_across_their_axes` |
| 0.260 s | 0.371 s (0.275-4.847, 45) | 13x | 0.358 s (1.04x) | `step-import::all onb_wild_normal_census::no_wild_face_sits_on_the_frame_seam` |
| 0.259 s | 0.386 s (0.251-2.008, 163) | 5x | 0.335 s (1.15x) | `sweep::all a_face_off_the_tangent_ruling::a_cylinder_wall_ending_at_the_ruling_is_read_by_its_reach` |
| 0.254 s | 0.344 s (0.262-1.964, 45) | 6x | absent (p90 ≤ 0.3 s) | `step-import::all freecad::cross_dialect_fixed_point` |
| 0.254 s | 0.362 s (0.253-3.153, 163) | 9x | absent (p90 ≤ 0.3 s) | `sweep::all blend_per_shell_carry::a_shell_carved_in_place_matches_it_carved_alone_then_unioned` |
| 0.251 s | 0.347 s (0.234-3.048, 162) | 9x | absent (p90 ≤ 0.3 s) | `sweep::all reach_continuation::the_stack_is_a_legal_operand` |
| 0.251 s | 0.370 s (0.258-17.632, 163) | 48x | 0.345 s (1.07x) | `sweep::all band_planar_consume::a_bore_inside_the_sliver_of_a_non_right_dihedral_goes_at_the_closed_form` |

### The huge maxima

None of the 30 retries, draws random iterations, or loops against a
timeout: every one does a fixed amount of work. The maxima come from
the PR-run readings the drift check gathers over 72 h, and those runs
are branch heads, not main. In `sweep::all` (about 163 runs), 20 of the 23
outliers there have a maximum between 2 s and 61.5 s while their minimum sits at
their alone time. Many unrelated tests in one binary spiking like that
reads as a few slow runs: a branch carrying its own slowdown, or a
contended runner. It does not read as each test being unstable.
The log gives each test's range, not which run set its maximum, so
this is not checked. The same holds for `step-import::all` (45 runs),
whose three outliers peak at 26.9 s, 9.3 s and 4.8 s.

## The outliers

### `sweep::all germ_cone_section_rows::the_preview_pairs_clear_with_the_sweeps_events` (0.607 s alone; median 0.887 s, 0.624-1.410 s over 160 runs)

It asks `topo::test_support::section_report` (the crossings path's
section certificate) ten times: five preview fixtures against the
preview cone, with the cone as `A` and as `B`
(`crates/sweep/tests/germ_cone_section_rows.rs:310`). Its file's
siblings `an_oblique_rod_bites_one_loop_interior_to_both_faces`
(0.462 s alone), `a_ball_across_a_generator_edge_clears_by_w4_through_the_door`
(0.389 s) and `a_parallel_pin_meets_the_cone_in_loops_cleared_on_the_pin`
(0.299 s) all moved too. None of the four was over 0.3 s p90 on 11-22,
so the file is at least 1.5-3x slower. The file has had no content
edit since `d49f9d66e8` (11-23, landed in PR 7637), which widened the
verdicts these rows accept when the section value began listing the
loops on the operation's region. The code they exercise,
`crates/topo/src/boolean/section_cert*`, took SECTCONE's cone-on-the-value
merges in the window: PR 7354 (`4a94f7109b`, 11-22), 7395
(`f5744c8c20`, 11-23), 7637 (`59c937893a`, 11-24), 7457 (`dcc7f8041e`,
11-24) and 7725 (`3cf63557ef`, 11-24). Which of them added the cost is
unsure: none is timed. Owner: SECTCONE, filed there as
`the-germ-cone-section-rows-run-three-times-slower-than-on-11-22`.

### `sweep::all germ_cone_section_rows::an_oblique_rod_bites_one_loop_interior_to_both_faces` (0.462 s alone; median 0.667 s, 0.479-1.765 s)

It runs one section reading (`cone_verdicts`) and one
no-crossings certificate on the preview cone against a rotated rod
(`germ_cone_section_rows.rs:220`). It is the same file and the same
reading as above.

### `step-import::all review_r1_tier_gate_probes::r1_import_is_deterministic_for_a_gated_body` (0.509 s alone; median 0.715 s, 0.526-26.861 s over 45 runs)

It imports `composed_die.step` and `band_a.stp` twice each and compares
the two bodies' full `Debug` renderings
(`crates/step-import/tests/review_r1_tier_gate_probes.rs:767`).
It is 2.08x its 11-22 median, while the other step-import rows here
are at 0.91-1.06x. That gap reads as a real regression in this test's
path. The 26.9 s maximum is one of the step-import binary's spikes
(above). One visible change: `composed_die.step` was regenerated in
`b5a35b27e7` (PR 7414, `8b164f8e9c`, 11-26, a full revolve's curved
wall as one band), so the file imported since then is a different
body. Whether that is the cause is unsure. The import's tier gate
(PR 7941, `641b6f38f1`, 12-02, tier 3 checks maximal faces) and
IMPORTGATE's PR 8389 (`125a9c6eeb`, 12-05) also changed the path, and
neither is timed either. Owner: IMPORTGATE, filed there as
`the-gated-body-import-determinism-row-runs-twice-as-slow-as-on-11-22`.

### `sweep::all blend_per_shell_carry::a_blend_beside_another_solid_builds_when_it_clears_it` (0.508 s alone; median 0.725 s, 0.507-6.049 s)

It builds two bodies with booleans, each an island box inside a
cavity, and fillets them: 12 outer edges, then the 24 edges of a void
and its island in one request. It checks tier 3 and the closed-form
volumes (`crates/sweep/tests/blend_per_shell_carry.rs:329`). It is
2.27x its 11-22 median, the largest growth among the 58 with a
baseline. Its file has had no content edit since then: only
`a1f92bc442`, 11-22, a records fix pass. Its siblings
`a_carried_shell_is_byte_identical_down_to_its_pcurves` and
`a_shell_carved_in_place_matches_it_carved_alone_then_unioned` both
moved too, and neither was in the 11-22 file. `crates/sweep/src/blend/*`
took 42 merges in the window, and no single one stands out by
reading, so the cause is unsure. Owner: BAND, filed there as
`a-blend-beside-another-solid-runs-twice-as-slow-as-on-11-22`.

### `mesh::all issue111_az_needle::survives_az_stencil_tessellates_watertight` (0.440 s alone; median 0.749 s, 0.479-0.961 s over 26 runs)

It intersects the stencil-A prism with the Z prism, then tessellates
the result at δ 0.1, 0.01 and 0.001 and checks that each mesh is
watertight and has the exact volume
(`crates/mesh/tests/issue111_az_needle.rs:208`). Every carrier is a
line, so the three δ do the same work. It is 2.23x its 11-22 median.
The test file is unchanged since 11-15. `crates/mesh/src` took 36
TESSLANE and other merges since 11-22, among them 7615
(`9fc42bd473`, 12-05, certificate-decides) and 8613 (`0ca28ecdd8`,
12-07, rectangle faces). Which one is the cause is unsure. Its range is
narrow (0.479-0.961 s), so it is a steady cost and not a spike. Owner:
TESSLANE, filed there as
`the-az-stencil-tessellation-row-runs-twice-as-slow-as-on-11-22`.

### `topo::all holes_meeting_at_a_vertex::the_plate_less_the_wedges_union_records_its_splits_per_cone` (0.389 s; 1.47x since 11-22; max 7x)

It unions three wedges in every member order and subtracts each union
from a plate (`crates/topo/tests/holes_meeting_at_a_vertex.rs`). The
work grows with the number of orders. Its growth is at the top of the
ordinary band, so no row is filed; its code is the boolean zip, shared
by several `topo` programs.

### The rest: ordinary growth, a spiked maximum

Each of these does fixed work. Each grew since 11-22 by no more than
the ordinary band, or has no 11-22 reading. Each is listed only for a
PR-run maximum more than 5x its median, which the section above
reads as the binary's slow runs. No row is filed for any of them.

- `sweep::all reach_split_gate_azimuth::every_cut_into_a_partial_turn_sphere_face_refuses_at_the_gate`
  (0.388 s, max 4.2 s): at least 80 cuts per fixture, each in every
  pose, all refused at the gate. A fixed loop.
- `sweep::all curved_coincident_fates::a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order`
  (0.374 s, 1.37x, max 4.6 s) and `…::a_rod_at_a_box_edge_borders_alike_in_either_order`
  (0.296 s, 1.10x, max 2.5 s): each op in both orders on coincident
  walls.
- `sweep::all bisector_lane_stubs::a_slanted_stub_builds_every_operation_at_the_quadratures_intersection`
  (0.345 s, 1.04x, max 61.5 s): four booleans in two poses against a
  2000-step quadrature. Its 61.5 s is the largest single reading in the
  window. Its median has not moved since 11-22.
- `stl::all review_m2_pr7::the_acceptance_exports_parse_back_honestly_and_never_drift`
  (0.337 s, 1.38x, max 3.7 s over 23 runs): one tessellation of the
  eleven-body acceptance set, then every export law on it.
- `sweep::all a_blend_leaves_a_smooth_edge_as_it_is::a_two_arc_bore_with_every_edge_requested_rounds_and_leaves_its_struts`
  (0.328 s, max 7.2 s): a fillet and a chamfer of every edge of a
  bored block.
- `sweep::all germ_plane_torus_chord::a_bar_on_the_donuts_meridian_plane_builds_its_true_body`
  (0.326 s, 1.20x, max 27.5 s) and `…::tangs_tube_on_a_latitude_builds_its_true_body`
  (0.270 s, 1.02x, max 13.7 s): a 200,000-point quasi-random Monte
  Carlo of the meet (fixed sequence), then six ops, each checked for
  tier 3, pinned volume and 48 containment points
  (`crates/sweep/tests/germ_plane_torus_chord.rs:166`).
- `sweep::all review_cleave_wrongarc::axis_parallel_cuts_left_to_the_book_rule_still_answer`
  (0.312 s, 1.08x, max 2.5 s): 24 axis-parallel cuts of turned
  cylinders.
- `sweep::all pis_arc_capped_poses::every_tilted_cut_section_face_is_counter_clockwise`
  (0.299 s, 1.22x, max 24.5 s) and `sweep::all pis_cut_cavity::every_section_face_passes_check_6`
  (0.289 s, 1.12x, max 9.3 s): each builds its file's whole corpus of
  tilted-cut splits, then reads the section faces' senses (and tier 3).
- `sweep::all blend_per_shell_carry::a_carried_shell_is_byte_identical_down_to_its_pcurves`
  (0.297 s, max 4.0 s) and `…::a_shell_carved_in_place_matches_it_carved_alone_then_unioned`
  (0.254 s, max 3.2 s): fillets of one shell of two-shell bodies (see
  the BAND row above).
- `step-import::all probe_vol::measured_relative_volume_agreement`
  (0.296 s, 1.06x, max 9.3 s), `step-import::all onb_wild_normal_census::no_wild_face_sits_on_the_frame_seam`
  (0.260 s, 1.04x, max 4.8 s) and `step-import::all freecad::cross_dialect_fixed_point`
  (0.254 s, max 1.96 s): imports of the wild corpus (and, for the
  last, a round trip through export).
- `sweep::all review_fillet_e2_probes::a_ring_of_arcs_of_two_circles_is_metered_arc_by_arc`
  (0.291 s, max 8.3 s): two overlapping bores, subtracted in both
  orders, then filleted.
- `sweep::all review_blend3_r1_probes::r1_one_fillet_request_carries_both_convexity_signs`
  (0.282 s, max 3.2 s): a vented cavity, then one fillet request over
  both convexities.
- `sweep::all a_plane_across_a_one_face_wall::a_one_site_loop_beside_matched_ones`
  (0.276 s, 1.08x, max 2.0 s): every op on a tube beside a box edge.
- `sweep::all rehome_rings_lune::a_boolean_carries_a_lune_bore_with_its_half`
  (0.266 s, 1.21x, max 3.2 s), `sweep::all split_across_a_revolve_seam::a_counterbore_and_a_cone_socket_split_across_their_axes`
  (0.266 s, 1.02x, max 6.7 s) and `sweep::all a_face_off_the_tangent_ruling::a_cylinder_wall_ending_at_the_ruling_is_read_by_its_reach`
  (0.259 s, 1.15x, max 2.0 s): fixed loops of splits and booleans over
  a few fixtures and poses.
- `sweep::all reach_continuation::the_stack_is_a_legal_operand`
  (0.251 s, max 3.0 s) and `sweep::all band_planar_consume::a_bore_inside_the_sliver_of_a_non_right_dihedral_goes_at_the_closed_form`
  (0.251 s, 1.07x, max 17.6 s): a few unions, and four fillets or
  chamfers of a dihedral.

## What is needed

Nothing more on GREEN: the 90 rows are in the slow set, and the four
slowdowns that read as real are filed on their owners (SECTCONE,
IMPORTGATE, BAND, TESSLANE). If the drift check's log named the run
behind each maximum, the spikes above could be told apart from
branch-only slowdowns. That is a possible change to
`scripts/fast-set-drift.py`, and it is not filed.
