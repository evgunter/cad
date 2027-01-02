//! Aggregated integration-test binary for `geom-brep`.
//!
//! Every `tests/*.rs` suite is included here VERBATIM via `#[path]`, so
//! this one binary stands in for one test target per suite.
//! The suite count is deliberately NOT restated in prose here:
//! `every_suite_file_is_aggregated` below checks this file against the
//! directory on every run, and a number written out beside it is a
//! second, unchecked copy of a set the compiler already knows.
//!
//! Each suite keeps its own `//!` docs and its inner attributes
//! (`#![cfg(feature = "probe")]` and friends work as module-level
//! attributes). What it does not carry is a helper of its own that another
//! suite also carries: the shared helper tree is declared once, below, as a
//! module of THIS root, and a suite that wants a piece of it says
//! `use crate::shared::<module>;`. One declaration is one parse, one
//! resolve, one type-check and one codegen of that helper per binary
//! rather than one per suite that spelled it out.
//!
//! What that gives up: a suite that reaches for `crate::shared` is no longer
//! compilable as its own crate root, because `crate::` now names this
//! binary. Nothing in the tree compiles them that way — `autotests = false`
//! plus the guard below make this file the only root — but it was true
//! before and is not now.
//!
//! WHY ONE BINARY: on the CI runner (2 vCPU) the per-binary codegen+link
//! constant dominated the workspace build job — the suites are small, so
//! that constant was the bill. The figures are deliberately NOT restated
//! here: they were measured once, nothing in the repo re-takes them, and
//! the LINK/DEBUGINFO note in .github/workflows/ci.yml is the one place
//! that carries them with their date, their provenance run and the record
//! of what has since changed.
//!
//! ADDING A SUITE: drop the file in `tests/` AND add a `#[path]` line
//! below. `autotests = false` in Cargo.toml means a file that is not
//! listed here does not compile and does not run — `every_suite_file_is_
//! aggregated` below fails loudly if you forget.
//!
//! Test IDs gain a module prefix (`export::round_trip` rather than
//! `round_trip`, under binary `all` rather than binary `export`); the set
//! of tests is otherwise identical.

// The shared helper tree, declared ONCE for the whole binary. This file is
// the crate root, so a plain `mod` resolves against `tests/` —
// `tests/shared/mod.rs` — and every consumer reaches that one instance
// through `use crate::shared::<module>;`.
//
// NO `#[path]` ON IT, deliberately: a `#[path = "..."]` line in this file is
// the aggregation guard's census of SUITE files
// (`every_suite_file_is_aggregated` counts them against the directory walk),
// and a helper module directory is not a suite. `mod` without the attribute
// is also what `test_utils::source::suite_files` assumes when it skips a
// directory carrying a `mod.rs`.
mod shared;

#[path = "a_bands_contact_is_read_from_its_description.rs"]
mod a_bands_contact_is_read_from_its_description;
#[path = "a_blend_section_is_a_shared_row_of_its_bands.rs"]
mod a_blend_section_is_a_shared_row_of_its_bands;
#[path = "a_cap_reached.rs"]
mod a_cap_reached;
#[path = "a_coaxial_pair_touches_along_its_meridians_tangent_points.rs"]
mod a_coaxial_pair_touches_along_its_meridians_tangent_points;
#[path = "a_conic_crosses_a_spheroid.rs"]
mod a_conic_crosses_a_spheroid;
#[path = "a_conic_images_channels_are_checked_before_they_are_read.rs"]
mod a_conic_images_channels_are_checked_before_they_are_read;
#[path = "a_conics_bound_off_a_plane_holds_over_its_span.rs"]
mod a_conics_bound_off_a_plane_holds_over_its_span;
#[path = "a_duals_edge_door_reads_no_stated_image.rs"]
mod a_duals_edge_door_reads_no_stated_image;
#[path = "a_far_sections_chart_image_is_read_from_its_stored_point.rs"]
mod a_far_sections_chart_image_is_read_from_its_stored_point;
#[path = "a_line_crosses_a_spheroid.rs"]
mod a_line_crosses_a_spheroid;
#[path = "a_line_meets_a_screws_wall_in_its_section.rs"]
mod a_line_meets_a_screws_wall_in_its_section;
#[path = "a_line_meets_a_spline_chart_where_newtons_method_does.rs"]
mod a_line_meets_a_spline_chart_where_newtons_method_does;
#[path = "a_plane_against_a_cone_is_built_on_the_section_value.rs"]
mod a_plane_against_a_cone_is_built_on_the_section_value;
#[path = "a_plane_against_a_torus_routes_as_its_pose_reads.rs"]
mod a_plane_against_a_torus_routes_as_its_pose_reads;
#[path = "a_plane_cuts_a_spheroid.rs"]
mod a_plane_cuts_a_spheroid;
#[path = "a_plane_face_reads_its_strip.rs"]
mod a_plane_face_reads_its_strip;
#[path = "a_plane_is_read_wherever_it_is_stated.rs"]
mod a_plane_is_read_wherever_it_is_stated;
#[path = "a_plane_torus_closed_form_serves_its_circles_within_the_band_at_any_lever.rs"]
mod a_plane_torus_closed_form_serves_its_circles_within_the_band_at_any_lever;
#[path = "a_plane_torus_closed_pose_is_built_on_the_section_value.rs"]
mod a_plane_torus_closed_pose_is_built_on_the_section_value;
#[path = "a_ray_and_a_torus_turned_together.rs"]
mod a_ray_and_a_torus_turned_together;
#[path = "a_refused_window_survives_a_signed_speed_floor.rs"]
mod a_refused_window_survives_a_signed_speed_floor;
#[path = "a_seam_of_two_bands_ends_at_its_node.rs"]
mod a_seam_of_two_bands_ends_at_its_node;
#[path = "a_sections_curve_rests_on_its_class.rs"]
mod a_sections_curve_rests_on_its_class;
#[path = "a_shared_row_is_certified_per_wall.rs"]
mod a_shared_row_is_certified_per_wall;
#[path = "a_sphere_face_reads_no_datum_at_a_lever.rs"]
mod a_sphere_face_reads_no_datum_at_a_lever;
#[path = "a_spheroid_face_carries_its_rates.rs"]
mod a_spheroid_face_carries_its_rates;
#[path = "a_spheroid_face_measures_its_closed_form.rs"]
mod a_spheroid_face_measures_its_closed_form;
#[path = "a_spheroid_face_with_an_edge_aslant.rs"]
mod a_spheroid_face_with_an_edge_aslant;
#[path = "a_spheroid_is_read_or_refused_as_unbuilt.rs"]
mod a_spheroid_is_read_or_refused_as_unbuilt;
#[path = "a_tangency_the_region_does_not_reach_is_no_verdict.rs"]
mod a_tangency_the_region_does_not_reach_is_no_verdict;
#[path = "a_tangent_circle_the_region_is_clear_of_is_not_listed.rs"]
mod a_tangent_circle_the_region_is_clear_of_is_not_listed;
#[path = "a_thin_lemons_volume_keeps_its_digits.rs"]
mod a_thin_lemons_volume_keeps_its_digits;
#[path = "a_thin_loop_is_one_branch.rs"]
mod a_thin_loop_is_one_branch;
#[path = "a_touch_identity_is_zero_only_where_every_member_is_on_both_operands.rs"]
mod a_touch_identity_is_zero_only_where_every_member_is_on_both_operands;
#[path = "a_touch_is_shown_by_its_two_distances.rs"]
mod a_touch_is_shown_by_its_two_distances;
#[path = "a_touch_over_a_box_is_its_members_touches.rs"]
mod a_touch_over_a_box_is_its_members_touches;
#[path = "an_edge_off_its_spline_wall_ends_as_its_incidence_read.rs"]
mod an_edge_off_its_spline_wall_ends_as_its_incidence_read;
#[path = "an_elliptic_cylinder_beside_a_parallel_one.rs"]
mod an_elliptic_cylinder_beside_a_parallel_one;
#[path = "an_elliptic_cylinder_crosses_a_cylinder.rs"]
mod an_elliptic_cylinder_crosses_a_cylinder;
#[path = "an_elliptic_cylinder_face.rs"]
mod an_elliptic_cylinder_face;
#[path = "an_elliptic_cylinder_meets_a_ball_and_a_ring.rs"]
mod an_elliptic_cylinder_meets_a_ball_and_a_ring;
#[path = "an_elliptic_cylinder_meets_a_cone.rs"]
mod an_elliptic_cylinder_meets_a_cone;
#[path = "an_elliptic_cylinder_wall.rs"]
mod an_elliptic_cylinder_wall;
#[path = "an_intersections_crossing_between_samples_is_read_over_its_span.rs"]
mod an_intersections_crossing_between_samples_is_read_over_its_span;
#[path = "an_iso_family_reads_the_edges_span.rs"]
mod an_iso_family_reads_the_edges_span;
#[path = "an_iso_image_holds_its_line.rs"]
mod an_iso_image_holds_its_line;
#[path = "an_r3_edge_ends_at_a_node_only_within_eps.rs"]
mod an_r3_edge_ends_at_a_node_only_within_eps;
#[path = "analytic_rung3_certificate.rs"]
mod analytic_rung3_certificate;
#[path = "approx_surface.rs"]
mod approx_surface;
#[path = "arc_eval_anchor.rs"]
mod arc_eval_anchor;
#[path = "bool5_wedge_arm.rs"]
mod bool5_wedge_arm;
#[path = "bool5r1_probes.rs"]
mod bool5r1_probes;
#[path = "bool5r2_wedge_probes.rs"]
mod bool5r2_wedge_probes;
#[path = "budget_faces.rs"]
mod budget_faces;
#[path = "cert1_r1_probes.rs"]
mod cert1_r1_probes;
#[path = "cert1_sphere_polar.rs"]
mod cert1_sphere_polar;
#[path = "cert3r1_e2e.rs"]
mod cert3r1_e2e;
#[path = "cert5_arm_and_cells.rs"]
mod cert5_arm_and_cells;
#[path = "cert5_r1_patch_probes.rs"]
mod cert5_r1_patch_probes;
#[path = "chart_box_span.rs"]
mod chart_box_span;
#[path = "chart_singularity_locate.rs"]
mod chart_singularity_locate;
#[path = "chart_singularity_sweep.rs"]
mod chart_singularity_sweep;
#[path = "closed_form_limb2.rs"]
mod closed_form_limb2;
#[path = "cone_torus_pose.rs"]
mod cone_torus_pose;
#[path = "growth.rs"]
mod growth;
#[path = "growth_region.rs"]
mod growth_region;

#[path = "a_closed_box_reads_as_its_members.rs"]
mod a_closed_box_reads_as_its_members;
#[path = "a_column_in_band_of_a_side.rs"]
mod a_column_in_band_of_a_side;
#[path = "a_cone_face_reads_no_datum_at_a_lever.rs"]
mod a_cone_face_reads_no_datum_at_a_lever;
#[path = "a_conics_form_on_a_cone_is_a_number_at_every_slope_held.rs"]
mod a_conics_form_on_a_cone_is_a_number_at_every_slope_held;
#[path = "a_cylinder_face_reads_no_datum_at_a_lever.rs"]
mod a_cylinder_face_reads_no_datum_at_a_lever;
#[path = "a_torus_face_is_measured_by_its_bit.rs"]
mod a_torus_face_is_measured_by_its_bit;
#[path = "a_torus_face_reads_no_datum_at_a_lever.rs"]
mod a_torus_face_reads_no_datum_at_a_lever;
#[path = "an_iso_image_over_a_box_answers_as_its_members.rs"]
mod an_iso_image_over_a_box_answers_as_its_members;
#[path = "axis_rows_read_as_one_sum.rs"]
mod axis_rows_read_as_one_sum;
#[path = "certify_turn_rule.rs"]
mod certify_turn_rule;
#[path = "computed_values_enter_as_unknowns.rs"]
mod computed_values_enter_as_unknowns;
#[path = "cone_pair_section.rs"]
mod cone_pair_section;
#[path = "conic_sizes_are_decided.rs"]
mod conic_sizes_are_decided;
#[path = "coplanar_ellipses_one_locus.rs"]
mod coplanar_ellipses_one_locus;
#[path = "cylinder_green_conditioning.rs"]
mod cylinder_green_conditioning;
#[path = "cylinder_pair_section.rs"]
mod cylinder_pair_section;
#[path = "d290_r2_e2e.rs"]
mod d290_r2_e2e;
#[path = "decoration_plane_mint.rs"]
mod decoration_plane_mint;
#[path = "each_pair_of_kinds_lists_the_curves_it_shares.rs"]
mod each_pair_of_kinds_lists_the_curves_it_shares;
#[path = "edge_extent_bounds.rs"]
mod edge_extent_bounds;
#[path = "ellipse_semi_axis_order_gate.rs"]
mod ellipse_semi_axis_order_gate;
#[path = "end_samples_read_the_carrier.rs"]
mod end_samples_read_the_carrier;
#[path = "exhaust_lane_meters.rs"]
mod exhaust_lane_meters;
#[path = "flat_cone_harmonic_images.rs"]
mod flat_cone_harmonic_images;
#[path = "flat_cone_tilted_ellipse.rs"]
mod flat_cone_tilted_ellipse;
#[path = "foot_and_phase_rows.rs"]
mod foot_and_phase_rows;
#[path = "germ_pose_gate.rs"]
mod germ_pose_gate;
#[path = "implicit_chart_section.rs"]
mod implicit_chart_section;
#[path = "imported_chart_arc_rim.rs"]
mod imported_chart_arc_rim;
#[path = "interior_iso_column.rs"]
mod interior_iso_column;
#[path = "interior_iso_review.rs"]
mod interior_iso_review;
#[path = "intersect_table.rs"]
mod intersect_table;
#[path = "m4_remint_headroom.rs"]
mod m4_remint_headroom;
#[path = "m4_remint_sliver.rs"]
mod m4_remint_sliver;
#[path = "m5_pr12_circle_certificate.rs"]
mod m5_pr12_circle_certificate;
#[path = "m5_pr7_ssi.rs"]
mod m5_pr7_ssi;
#[path = "m5_pr9_tangent.rs"]
mod m5_pr9_tangent;
#[path = "m7_8_plane_nurbs_edge.rs"]
mod m7_8_plane_nurbs_edge;
#[path = "m8_f67_r1_probes.rs"]
mod m8_f67_r1_probes;
#[path = "marched_windings.rs"]
mod marched_windings;
#[path = "no_tangent_curve_is_an_answer_only_where_a_pose_is_decided.rs"]
mod no_tangent_curve_is_an_answer_only_where_a_pose_is_decided;
#[path = "off_coaxial_drift_oracle.rs"]
mod off_coaxial_drift_oracle;
#[path = "offa_r1_probes.rs"]
mod offa_r1_probes;
#[path = "offb_r1_probes.rs"]
mod offb_r1_probes;
#[path = "onb_wall_frame_interval.rs"]
mod onb_wall_frame_interval;
#[path = "onpair_plane_nurbs.rs"]
mod onpair_plane_nurbs;
#[path = "pads_at_the_least_eps.rs"]
mod pads_at_the_least_eps;
#[path = "pair_section.rs"]
mod pair_section;
#[path = "patch_distance_sup_fuzz.rs"]
mod patch_distance_sup_fuzz;
#[path = "pcurve_frame_premise_rows.rs"]
mod pcurve_frame_premise_rows;
#[path = "plane_cone_arc.rs"]
mod plane_cone_arc;
#[path = "plane_nurbs_readings.rs"]
mod plane_nurbs_readings;
#[path = "pn_apex_pair_over_a_span.rs"]
mod pn_apex_pair_over_a_span;
#[path = "pn_apex_reach.rs"]
mod pn_apex_reach;
#[path = "pn_apex_tangent_generator.rs"]
mod pn_apex_tangent_generator;
#[path = "props_cone_apex_cap.rs"]
mod props_cone_apex_cap;
#[path = "props_cone_incidence.rs"]
mod props_cone_incidence;
#[path = "props_cone_ring.rs"]
mod props_cone_ring;
#[path = "props_cone_vector_area.rs"]
mod props_cone_vector_area;
#[path = "props_sphere_circle_loop.rs"]
mod props_sphere_circle_loop;
#[path = "props_sphere_pole_arc.rs"]
mod props_sphere_pole_arc;
#[path = "props_sphere_pole_side.rs"]
mod props_sphere_pole_side;
#[path = "r2_probe_sphere_polar.rs"]
mod r2_probe_sphere_polar;
#[path = "review_two_doors_1.rs"]
mod review_two_doors_1;
#[path = "section_acceleration_review.rs"]
mod section_acceleration_review;
#[path = "section_bounds.rs"]
mod section_bounds;
#[path = "section_reads_at_the_reach.rs"]
mod section_reads_at_the_reach;

#[path = "offb_r2_probes.rs"]
mod offb_r2_probes;

#[path = "cert7_r1_probes.rs"]
mod cert7_r1_probes;

#[path = "cert7_r2_probes.rs"]
mod cert7_r2_probes;

#[path = "cert10_r1_probes.rs"]
mod cert10_r1_probes;

#[path = "cert10r2_probes.rs"]
mod cert10r2_probes;

#[path = "offset_fit.rs"]
mod offset_fit;
#[path = "offset_fit_band_probes.rs"]
mod offset_fit_band_probes;
#[path = "ring2_r2_probes.rs"]
mod ring2_r2_probes;

#[path = "cert5_r2_probes.rs"]
mod cert5_r2_probes;
#[path = "chart_incidence.rs"]
mod chart_incidence;
#[path = "cone_incidence_fuzz.rs"]
mod cone_incidence_fuzz;
#[path = "far_walls_of_many_arcs.rs"]
mod far_walls_of_many_arcs;
#[path = "iso_parse_incidence.rs"]
mod iso_parse_incidence;
#[path = "offset_mint.rs"]
mod offset_mint;
#[path = "pcurve_cone_section.rs"]
mod pcurve_cone_section;
#[path = "pcurve_conic.rs"]
mod pcurve_conic;
#[path = "pcurve_general.rs"]
mod pcurve_general;
#[path = "pcurve_p1a_meter.rs"]
mod pcurve_p1a_meter;
#[path = "pcurve_p1b_r2_probes.rs"]
mod pcurve_p1b_r2_probes;
#[path = "pcurve_parameter_finding.rs"]
mod pcurve_parameter_finding;
#[path = "pcurve_villarceau.rs"]
mod pcurve_villarceau;
#[path = "periodic_chart_closure.rs"]
mod periodic_chart_closure;
#[path = "r1_pxn_probes.rs"]
mod r1_pxn_probes;
#[path = "r2_cert3_e2e.rs"]
mod r2_cert3_e2e;
#[path = "review_4553_pxn_probes.rs"]
mod review_4553_pxn_probes;
#[path = "review_6092_delta_probes.rs"]
mod review_6092_delta_probes;
#[path = "review_6092_probes.rs"]
mod review_6092_probes;
#[path = "review_6092_r2_probes.rs"]
mod review_6092_r2_probes;
#[path = "review_arceval_r1_probes.rs"]
mod review_arceval_r1_probes;
#[path = "review_flux_probes_r1.rs"]
mod review_flux_probes_r1;
#[path = "review_m2_pr3_certify.rs"]
mod review_m2_pr3_certify;
#[path = "review_m2_pr7_props.rs"]
mod review_m2_pr7_props;
#[path = "review_m5_pr3_e2e.rs"]
mod review_m5_pr3_e2e;
#[path = "review_m5_pr7_adversarial.rs"]
mod review_m5_pr7_adversarial;
#[path = "review_m5_pr7_enclosure.rs"]
mod review_m5_pr7_enclosure;
#[path = "review_m5_pr7b_ssi.rs"]
mod review_m5_pr7b_ssi;
#[path = "review_m5_pr9_jet_probe.rs"]
mod review_m5_pr9_jet_probe;
#[path = "review_m6_3_chart_probes.rs"]
mod review_m6_3_chart_probes;
#[path = "review_pr12_meridian_probe.rs"]
mod review_pr12_meridian_probe;
#[path = "review_r1_rational_probes.rs"]
mod review_r1_rational_probes;
#[path = "revolved_point_anchor.rs"]
mod revolved_point_anchor;
#[path = "rim_dim_review_probes.rs"]
mod rim_dim_review_probes;
#[path = "rim_dim_scale_twins.rs"]
mod rim_dim_scale_twins;
#[path = "s58_iso_rectangle.rs"]
mod s58_iso_rectangle;
#[path = "s81_one_rim_level_rule.rs"]
mod s81_one_rim_level_rule;
#[path = "sketch_segment_restriction.rs"]
mod sketch_segment_restriction;
#[path = "span_meter_dim_twins.rs"]
mod span_meter_dim_twins;
#[path = "spans_of_one_spline.rs"]
mod spans_of_one_spline;
#[path = "sphere_torus_ssi.rs"]
mod sphere_torus_ssi;
#[path = "spline_pair_any_carrier.rs"]
mod spline_pair_any_carrier;
#[path = "spline_pair_arc_rim.rs"]
mod spline_pair_arc_rim;
#[path = "ssi_limb3_one_arc.rs"]
mod ssi_limb3_one_arc;
#[path = "stopped_foot_rows.rs"]
mod stopped_foot_rows;
#[path = "stored_span_winding_bound.rs"]
mod stored_span_winding_bound;

test_utils::every_suite_file_is_aggregated!();

#[path = "r2_probes.rs"]
mod r2_probes;
#[path = "review_probes_m8_4.rs"]
mod review_probes_m8_4;
#[path = "review_r1_turn_probes.rs"]
mod review_r1_turn_probes;

#[path = "r1_perimeter_probes.rs"]
mod r1_perimeter_probes;

#[path = "r2_cert6_probes.rs"]
mod r2_cert6_probes;

#[path = "cert6_gauge_rows.rs"]
mod cert6_gauge_rows;

#[path = "n2r1_probes.rs"]
mod n2r1_probes;

#[path = "cert_n2r2_class3_probes.rs"]
mod cert_n2r2_class3_probes;

#[path = "cert_n2r2_class56_probes.rs"]
mod cert_n2r2_class56_probes;

#[path = "incidence_at_the_shape_door.rs"]
mod incidence_at_the_shape_door;
#[path = "iso_rectangle_door.rs"]
mod iso_rectangle_door;
#[path = "kstats_escalation_channel.rs"]
mod kstats_escalation_channel;
#[path = "mesh10r1_probes.rs"]
mod mesh10r1_probes;
#[path = "mesh10r2_probes.rs"]
mod mesh10r2_probes;
#[path = "mesh11_arc_branch.rs"]
mod mesh11_arc_branch;
#[path = "mesh11r1_probes.rs"]
mod mesh11r1_probes;
#[path = "mesh11r2_base_probes.rs"]
mod mesh11r2_base_probes;
#[path = "mesh11r2_probes.rs"]
mod mesh11r2_probes;
#[path = "mesh12_saturated_span.rs"]
mod mesh12_saturated_span;
#[path = "nurbs_nurbs_section.rs"]
mod nurbs_nurbs_section;
#[path = "pcurve_mirror_v.rs"]
mod pcurve_mirror_v;

#[path = "one_sum_differential.rs"]
mod one_sum_differential;
#[path = "pcurve_spiric.rs"]
mod pcurve_spiric;
#[path = "r2_mesh7_door_probes.rs"]
mod r2_mesh7_door_probes;
#[path = "review_boundary_move.rs"]
mod review_boundary_move;
#[path = "span_reach_hunt.rs"]
mod span_reach_hunt;
#[path = "sphere_loop_junctions.rs"]
mod sphere_loop_junctions;
#[path = "tangent_gap_hull_reads_the_signed_separation.rs"]
mod tangent_gap_hull_reads_the_signed_separation;
#[path = "tangent_witness_reads_limb_2.rs"]
mod tangent_witness_reads_limb_2;
#[path = "the_cone_poses_read_elsewhere_are_listed_through_their_door.rs"]
mod the_cone_poses_read_elsewhere_are_listed_through_their_door;
#[path = "the_reading_of_an_edge_on_a_loop_ends_at_its_vertices.rs"]
mod the_reading_of_an_edge_on_a_loop_ends_at_its_vertices;
#[path = "tori_coincide.rs"]
mod tori_coincide;
#[path = "torus_chart_guards.rs"]
mod torus_chart_guards;
#[path = "torus_doors_ssi.rs"]
mod torus_doors_ssi;
#[path = "torus_gap.rs"]
mod torus_gap;
#[path = "torus_gap_near_tangent.rs"]
mod torus_gap_near_tangent;
#[path = "torus_meridian_radial.rs"]
mod torus_meridian_radial;
