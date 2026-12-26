| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bisect@ssi/one_arc.rs:1436 | 4096 | 6984238 | 10 | 376 s | 4096 | 1.57 us | 8.08 us | 22.9 us | 2.24 ms | 14.6 | 1.43e+03 | 33.1 ms, 93.9 ms | 0% | 0, 0 ns |
| … 16 and more | | 192213 | | | | 3.83 us | 8.6 us | 15.1 us | 255 us | 3.95 | 66.6 | 35.2 ms, 62 ms | | |
| offset_fit | 16384 | 98 | 27 | 138 s | 13326 | 302 us | 685 us | 1.17 ms | 1.68 ms | 3.86 | 5.54 | 11.2 s, 19.1 s | 0% | 2, 1.3 us |
| … 64 and more | | 96 | | | | 314 us | 693 us | 1.17 ms | 1.68 ms | 3.72 | 5.33 | 11.4 s, 19.1 s | | |
| quad@props/quad/run.rs:788 | none | 97 | 73 | 120 s | 55923840 | 1.01 us | 5.04 us | 38.7 us | 47.5 us | 38.3 | 47 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@ssi/exhaust.rs:920 | 200000 | 2722 | 9 | 85.9 s | 200000 | 229 ns | 2.16 us | 39.5 us | 1.93 ms | 172 | 8.43e+03 | 433 ms, 7.91 s | 0% | 0, 0 ns |
| … 781 and more | | 397 | | | | 3.51 us | 6.76 us | 54 us | 285 us | 15.4 | 81.2 | 1.35 s, 10.8 s | | |
| counter@ssi/certify.rs:2200 | 18736 | 729 | 0 | 17.6 s | 159 | 274 us | 967 us | 2.74 ms | 7.22 ms | 9.98 | 26.3 | 18.1 s, 51.2 s | 0% | 6092, 667 ms |
| … 73 and more | | 42 | | | | 133 us | 346 us | 1.2 ms | 1.33 ms | 8.97 | 9.99 | 6.49 s, 22.4 s | | |
| bisect@pair_section/ruling.rs:3453 | 2164800 | 190 | 0 | 9.03 s | 161592 | 5.32 us | 8.3 us | 12 us | 18.4 us | 2.25 | 3.46 | 18 s, 26 s | 0% | 0, 0 ns |
| … 8456 and more | | 23 | | | | 8.32 us | 9.91 us | 16.8 us | 18.4 us | 2.01 | 2.21 | 21.4 s, 36.3 s | | |
| bisect@ssi/one_arc.rs:276 | 4096 | 27024 | 0 | 6.43 s | 41 | 61.3 us | 139 us | 382 us | 2.41 ms | 6.23 | 39.4 | 568 ms, 1.56 s | 0% | 0, 0 ns |
| … 16 and more | | 58 | | | | 69.2 us | 93.5 us | 224 us | 238 us | 3.23 | 3.43 | 383 ms, 917 ms | | |
| counter@pair_section/gap.rs:742 | 16384 | 2985 | 272 | 6.37 s | 16832 | 671 ns | 1.35 us | 2.42 us | 440 us | 3.61 | 656 | 22.2 ms, 39.7 ms | 100% | 0, 0 ns |
| … 64 and more | | 2107 | | | | 856 ns | 1.53 us | 2.25 us | 440 us | 2.63 | 514 | 25 ms, 36.8 ms | | |
| bisect@pair_section/gap.rs:749 | 32800 | 2985 | 0 | 6.36 s | 16832 | 661 ns | 1.34 us | 2.38 us | 440 us | 3.61 | 665 | 44.1 ms, 78.2 ms | 0% | 0, 0 ns |
| … 128 and more | | 1900 | | | | 838 ns | 1.45 us | 2.01 us | 285 us | 2.4 | 340 | 47.5 ms, 65.9 ms | | |
| counter@carrier_image.rs:1135 | 24 | 119 | 0 | 5.2 s | 11 | 981 us | 6.14 ms | 15.1 ms | 467 ms | 15.4 | 476 | 147 ms, 362 ms | 100% | 745, 4.72 s |
| … 8 and more | | 7 | | | | 676 us | 2.37 ms | 2.69 ms | 2.72 ms | 3.98 | 4.03 | 56.8 ms, 64.6 ms | | |
| counter@carrier_image.rs:1136 | 4096 | 119 | 0 | 5.2 s | 461 | 53.1 us | 456 us | 3.87 ms | 467 ms | 72.8 | 8.8e+03 | 1.87 s, 15.8 s | 0% | 745, 4.72 s |
| … 16 and more | | 75 | | | | 43.2 us | 78.2 us | 826 us | 1.93 ms | 19.1 | 44.7 | 320 ms, 3.38 s | | |
| bisect@ssi/four.rs:452 | 4096 | 4880 | 0 | 4.73 s | 58 | 26.1 us | 46.1 us | 219 us | 1.52 ms | 8.38 | 58.3 | 189 ms, 898 ms | 0% | 0, 0 ns |
| … 16 and more | | 446 | | | | 155 us | 213 us | 234 us | 417 us | 1.51 | 2.69 | 873 ms, 958 ms | | |
| counter@ssi/certify.rs:1339 | 4096 | 26 | 0 | 4.48 s | 3422 | 12 us | 98.6 us | 182 us | 192 us | 15.2 | 16 | 404 ms, 747 ms | 0% | 719, 17.9 s |
| bisect@curve_pair/walk.rs:1666 | 4097 | 2 | 0 | 1.66 s | 153 | 40.3 us | 5.45 ms | 10.9 ms | 10.9 ms | 269 | 269 | 22.3 s, 44.5 s | 0% | 0, 0 ns |
| counter@pair_section/ruling.rs:2103 | 32769 | 3531 | 0 | 1.62 s | 21242 | 264 ns | 301 ns | 1.08 us | 2.35 ms | 4.1 | 8.9e+03 | 9.87 ms, 35.5 ms | 0% | 0, 0 ns |
| … 128 and more | | 559 | | | | 270 ns | 284 ns | 1.65 us | 2.35 ms | 6.11 | 8.69e+03 | 9.32 ms, 54.2 ms | | |
| FIT_REMOVAL_BUDGET | 16384 | 4 | 0 | 257 ms | 881 | 74.7 us | 84.3 us | 117 us | 117 us | 1.57 | 1.57 | 1.38 s, 1.92 s | 0% | 0, 0 ns |
| bisect@chart_singularity.rs:1098 | 32832 | 11881 | 0 | 158 ms | 166 | 143 ns | 188 ns | 266 ns | 2.77 us | 1.86 | 19.3 | 6.16 ms, 8.74 ms | 0% | 0, 0 ns |
| … 128 and more | | 66 | | | | 175 ns | 215 ns | 316 ns | 529 ns | 1.81 | 3.03 | 7.04 ms, 10.4 ms | | |
| bisect@curves/on_carrier.rs:1057 | 4096 | 36 | 0 | 154 ms | 221 | 5.88 us | 31.6 us | 131 us | 1.33 ms | 22.3 | 225 | 129 ms, 538 ms | 0% | 0, 0 ns |
| … 16 and more | | 16 | | | | 25.3 us | 108 us | 133 us | 134 us | 5.24 | 5.29 | 442 ms, 543 ms | | |
| spline_incidence::CELL_VISITS | 4096 | 58 | 0 | 22.4 ms | 58 | 7.32 us | 7.8 us | 8.42 us | 9.6 us | 1.15 | 1.31 | 32 ms, 34.5 ms | 0% | 0, 0 ns |
| … 16 and more | | 56 | | | | 7.38 us | 7.83 us | 8.45 us | 9.6 us | 1.14 | 1.3 | 32.1 ms, 34.6 ms | | |
| counter@chart_singularity.rs:1091 | 16384 | 743 | 0 | 15 ms | 51 | 1.06 us | 3.13 us | 12.8 us | 39.8 us | 12 | 37.5 | 51.2 ms, 209 ms | 86% | 11138, 178 ms |
| bisect@ssi/section.rs:509 | 400001 | 88 | 0 | 13 ms | 6144 | 664 ns | 2.05 us | 4.37 us | 11.7 us | 6.58 | 17.5 | 818 ms, 1.75 s | 0% | 105, 28.7 us |
| … 1562 and more | | 5 | | | | 490 ns | 560 ns | 678 ns | 678 ns | 1.38 | 1.38 | 224 ms, 271 ms | | |
| counter@edge_wedge.rs:1193 | 64 | 3 | 0 | 6.9 ms | 6 | 61.1 us | 74.7 us | 1.02 ms | 1.02 ms | 16.6 | 16.6 | 4.78 ms, 65 ms | 0% | 0, 0 ns |
| bisect@ssi/four.rs:568 | 513 | 21336 | 0 | 1.93 ms | 1 | 32.4 ns | 87.1 ns | 141 ns | 19.2 us | 4.35 | 592 | 44.7 us, 72.3 us | 0% | 0, 0 ns |
| bisect@intersect/section_bounds.rs:725 | 4104 | 67 | 0 | 1.85 ms | 69 | 1.61 us | 1.66 us | 2.72 us | 6.71 us | 1.69 | 4.17 | 6.82 ms, 11.2 ms | 0% | 0, 0 ns |
| … 16 and more | | 11 | | | | 1.52 us | 1.62 us | 2.97 us | 3.4 us | 1.95 | 2.24 | 6.66 ms, 12.2 ms | | |

bisect@ssi/one_arc.rs:1436
   least      109 ns a step, 1 steps, 109 ns, -, [(Box3, usize)] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {'roots': 1}
   most      2.24 ms a step, 1 steps, 2.24 ms, -, [(Box3, usize)] cone_pair_section::a_moved_cone_pairs_crossing_is_carried_to_it {'roots': 1}
   longest   7.88 us a step, 4096 steps, 32.3 ms, cap, [(Box3, usize)] cylinder_pair_section::thin_rods_read_crossing_at_the_region_and_refuse_typed {'roots': 1}
offset_fit
   least     32.8 us a step, 16 steps, 525 us, answer, [f64] offset_fit::degree_1_base_directions_fit_and_certify {'peak_cap': 2304, 'rounds': 1, 'peak': 16}
   most      1.68 ms a step, 2082 steps, 3.49 s, cap, [f64] a_cap_reached::a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit {'peak_cap': 2304, 'rounds': 6, 'peak': 1421}
   longest   1.24 ms a step, 10668 steps, 13.2 s, answer, [f64] a_cap_reached::a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit {'peak_cap': 4608, 'rounds': 8, 'peak': 4346}
quad@props/quad/run.rs:788
   least      266 ns a step, 1898688 steps, 506 ms, open, [] review_r1_rational_probes::probe_moebius_quarter_cylinder {}
   most      47.5 us a step, 1520 steps, 72.2 ms, cap, [] review_6092_delta_probes::a_three_ulp_span_against_a_four_ulp_one {}
   longest    957 ns a step, 20970240 steps, 20.1 s, cap, [] review_6092_r2_probes::near_coincident_knots_one_case {}
bisect@ssi/exhaust.rs:920
   least      137 ns a step, 1 steps, 137 ns, -, [(ParamSpan, u32)] m5_pr7_ssi::an_offset_inside_the_band_answers_by_its_distance_never_by_its_sign {'roots': 1}
   most      1.93 ms a step, 381 steps, 736 ms, -, [(UvRect, u32)] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {'roots': 1}
   longest   36.5 us a step, 200000 steps, 7.3 s, cap, [(UvRect, u32)] m5_pr7_ssi::an_unaffordable_chart_seed_floor_refuses_the_cell_budget_typed {'roots': 1}
counter@ssi/certify.rs:2200
   least     99.5 us a step, 89 steps, 8.86 ms, -, [] a_seam_of_two_bands_ends_at_its_node::a_seam_certifies_up_to_its_node {}
   most      7.22 ms a step, 4 steps, 28.9 ms, -, [] cone_pair_section::a_nodes_arcs_are_carried_to_the_apex {}
   longest   1.33 ms a step, 158 steps, 211 ms, -, [] cone_pair_section::a_partner_near_the_critical_tilt_on_an_oblique_axis_is_covered {}
bisect@pair_section/ruling.rs:3453
   least     2.57 us a step, 64 steps, 164 us, -, [(f64, f64, u32)] pair_section::a_seated_loop_has_no_start {'roots': 64}
   most      18.4 us a step, 15914 steps, 293 ms, -, [(f64, f64, u32)] cone_pair_section::moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node {'roots': 64}
   longest   9.21 us a step, 161592 steps, 1.49 s, -, [(f64, f64, u32)] cone_pair_section::a_moved_cone_pairs_crossing_is_carried_to_it {'roots': 64}
bisect@ssi/one_arc.rs:276
   least     27.3 us a step, 1 steps, 27.3 us, -, [(f64, f64, usize)] m5_pr7_ssi::a_region_is_reported_only_where_the_locus_is_within_eps {'roots': 1}
   most      2.41 ms a step, 1 steps, 2.41 ms, -, [(f64, f64, usize)] ssi_limb3_one_arc::a_declared_carrier_joining_the_folds_two_arcs_refuses_at_rest {'roots': 1}
   longest    238 us a step, 41 steps, 9.75 ms, answer, [(f64, f64, usize)] r1_pxn_probes::displacement_scan_finds_the_refusal_boundary_typed {'roots': 1}
counter@pair_section/gap.rs:742
   least      203 ns a step, 32 steps, 6.48 us, -, [] torus_gap::no_tangent_pose_reads_transverse_and_no_transverse_pose_reads_tangent {}
   most       440 us a step, 88 steps, 38.7 ms, -, [] torus_gap_near_tangent::no_other_scalar_reads_the_side_the_gap_contradicts {}
   longest   9.99 us a step, 7716 steps, 77.1 ms, -, [] torus_gap_near_tangent::no_other_scalar_reads_the_side_the_gap_contradicts {}
bisect@pair_section/gap.rs:749
   least      200 ns a step, 32 steps, 6.41 us, -, [Arc] torus_gap::no_tangent_pose_reads_transverse_and_no_transverse_pose_reads_tangent {'roots': 32}
   most       440 us a step, 88 steps, 38.7 ms, -, [Arc] torus_gap_near_tangent::no_other_scalar_reads_the_side_the_gap_contradicts {'roots': 32}
   longest   9.99 us a step, 7716 steps, 77.1 ms, -, [Arc] torus_gap_near_tangent::no_other_scalar_reads_the_side_the_gap_contradicts {'roots': 32}
counter@carrier_image.rs:1135
   least      262 us a step, 3 steps, 786 us, -, [] spline_pair_any_carrier::a_closed_form_carrier_between_two_spline_charts_meets_its_twins_verdict {}
   most       467 ms a step, 3 steps, 1.4 s, -, [] m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent {}
   longest    467 ms a step, 3 steps, 1.4 s, -, [] m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent {}
counter@carrier_image.rs:1136
   least     19.6 us a step, 120 steps, 2.35 ms, -, [] spline_pair_any_carrier::a_closed_form_carrier_between_two_spline_charts_meets_its_twins_verdict {}
   most       467 ms a step, 3 steps, 1.4 s, -, [] m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent {}
   longest    467 ms a step, 3 steps, 1.4 s, -, [] m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent {}
bisect@ssi/four.rs:452
   least     25.4 us a step, 1 steps, 25.4 us, -, [(Box4, usize)] spline_pair_any_carrier::the_door_certifies_a_closed_form_carrier_on_a_spline_pair {'roots': 1}
   most      1.52 ms a step, 1 steps, 1.52 ms, -, [(Box4, usize)] nurbs_nurbs_section::a_traced_pair_branchs_certificate_is_rests_bit_for_bit {'roots': 1}
   longest    314 us a step, 49 steps, 15.4 ms, answer, [(Box4, usize)] spline_pair_arc_rim::a_rim_ending_on_both_charts_sides_refuses_by_them {'roots': 1}
counter@ssi/certify.rs:1339
   least     5.93 us a step, 3337 steps, 19.8 ms, -, [] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {}
   most       192 us a step, 3040 steps, 584 ms, -, [] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {}
   longest    192 us a step, 3040 steps, 584 ms, -, [] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {}
bisect@curve_pair/walk.rs:1666
   least     40.3 us a step, 1 steps, 40.3 us, -, [(Piece<Sym<Interval>>, Piece<Sym<Interval>>)] spans_of_one_spline::two_boxed_rails_over_spans_apart_are_read_apart {'roots': 1}
   most      10.9 ms a step, 153 steps, 1.66 s, -, [(Piece<Sym<Interval>>, Piece<Sym<Interval>>)] spans_of_one_spline::a_crossing_where_the_run_ends_is_not_lost_over_a_box {'roots': 1}
   longest   10.9 ms a step, 153 steps, 1.66 s, -, [(Piece<Sym<Interval>>, Piece<Sym<Interval>>)] spans_of_one_spline::a_crossing_where_the_run_ends_is_not_lost_over_a_box {'roots': 1}
counter@pair_section/ruling.rs:2103
   least      243 ns a step, 94 steps, 22.9 us, -, [] pair_section::no_pose_off_the_band_moves_from_the_retired_formulas {}
   most      2.35 ms a step, 256 steps, 602 ms, -, [] a_touch_over_a_box_is_its_members_touches::a_touch_over_a_box_holds_every_members_touch {}
   longest   2.35 ms a step, 256 steps, 602 ms, -, [] a_touch_over_a_box_is_its_members_touches::a_touch_over_a_box_holds_every_members_touch {}
FIT_REMOVAL_BUDGET
   least     74.7 us a step, 633 steps, 47.3 ms, -, [f64] pcurve_conic::cylinder_chart_pcurve_fits_and_replays_deterministically {}
   most       117 us a step, 881 steps, 103 ms, -, [f64] pcurve_parameter_finding::fitted_cylinder_graph_is_chord_parameterized {}
   longest    117 us a step, 881 steps, 103 ms, -, [f64] pcurve_parameter_finding::fitted_cylinder_graph_is_chord_parameterized {}
bisect@chart_singularity.rs:1098
   least      111 ns a step, 64 steps, 7.13 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {'roots': 64}
   most      2.77 us a step, 64 steps, 177 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {'roots': 64}
   longest   2.77 us a step, 64 steps, 177 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {'roots': 64}
bisect@curves/on_carrier.rs:1057
   least     5.18 us a step, 1 steps, 5.18 us, -, [(Sym<Interval>, Sym<Interval>)] spans_of_one_spline::two_boxed_rails_over_spans_apart_are_read_apart {'roots': 1}
   most      1.33 ms a step, 1 steps, 1.33 ms, -, [(Sym<Interval>, Sym<Interval>)] spans_of_one_spline::a_crossing_where_the_run_ends_is_not_lost_over_a_box {'roots': 1}
   longest    122 us a step, 221 steps, 26.9 ms, -, [(Sym<Interval>, Sym<Interval>)] spans_of_one_spline::a_crossing_where_the_run_ends_is_not_lost_over_a_box {'roots': 1}
spline_incidence::CELL_VISITS
   least     5.49 us a step, 6 steps, 32.9 us, -, [Interval] spline_pair_arc_rim::an_in_band_certificate_reads_the_fitted_image_at_interval {}
   most       9.6 us a step, 50 steps, 480 us, -, [Interval] spline_pair_arc_rim::an_in_band_certificate_reads_the_fitted_image_at_interval {}
   longest   9.17 us a step, 54 steps, 495 us, -, [Interval] spline_pair_arc_rim::an_in_band_certificate_reads_the_fitted_image_at_interval {}
counter@chart_singularity.rs:1091
   least      577 ns a step, 51 steps, 29.4 us, -, [] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {}
   most      39.8 us a step, 1 steps, 39.8 us, -, [] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {}
   longest   2.13 us a step, 34 steps, 72.4 us, -, [] chart_singularity_sweep::small_arc_fuzz::small_arc_stars_on_sampled_carriers_read_their_poles_by_the_walk {}
bisect@ssi/section.rs:509
   least      490 ns a step, 6144 steps, 3.01 ms, -, [Vec<Interval>] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {'roots': 2048}
   most      11.7 us a step, 2 steps, 23.3 us, answer, [Vec<Interval>] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {'roots': 1024}
   longest    490 ns a step, 6144 steps, 3.01 ms, -, [Vec<Interval>] ssi_limb3_one_arc::a_side_whose_hull_is_loose_is_its_region_over_the_grid {'roots': 2048}
counter@edge_wedge.rs:1193
   least     61.1 us a step, 6 steps, 366 us, -, [] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {}
   most      1.02 ms a step, 6 steps, 6.09 ms, -, [] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {}
   longest   1.02 ms a step, 6 steps, 6.09 ms, -, [] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {}
bisect@ssi/four.rs:568
   least     21.9 ns a step, 1 steps, 21.9 ns, answer, [Box4] spline_pair_arc_rim::a_rim_on_both_walls_rows_reads_past_the_fitted_images_miss {'roots': 1}
   most      19.2 us a step, 1 steps, 19.2 us, answer, [Box4] spline_pair_arc_rim::a_rim_on_both_walls_rows_reads_past_the_fitted_images_miss {'roots': 1}
   longest   19.2 us a step, 1 steps, 19.2 us, answer, [Box4] spline_pair_arc_rim::a_rim_on_both_walls_rows_reads_past_the_fitted_images_miss {'roots': 1}
bisect@intersect/section_bounds.rs:725
   least      1.5 us a step, 20 steps, 30 us, answer, [(Vec<Vec3<Interval>>, Vec<Interval>)] an_r3_edge_ends_at_a_node_only_within_eps::an_edge_ends_at_an_apex_only_within_eps_of_it {'roots': 8}
   most      6.71 us a step, 8 steps, 53.7 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] analytic_rung3_certificate::a_split_child_reads_its_parents_proof_and_records_alike_at_both_scalars {'roots': 8}
   longest    3.4 us a step, 57 steps, 194 us, answer, [(Vec<Vec3<Interval>>, Vec<Interval>)] analytic_rung3_certificate::a_rational_carriers_tube_reads_its_whole_net {'roots': 8}
questions that charged nothing, of caps that no question above was charged to:
   counter@pair_section/spline_implicit/cells.rs:927: 10, 35.4 us
