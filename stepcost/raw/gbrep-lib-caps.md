| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bisect@ssi/exhaust.rs:920 | 200000 | 3081 | 0 | 216 s | 57259 | 268 ns | 153 us | 3.54 ms | 836 ms | 1.32e+04 | 3.12e+06 | 30.6 s, 707 s | 0% | 0, 0 ns |
| … 781 and more | | 107 | | | | 5.62 us | 48.3 us | 153 us | 1.64 ms | 27.2 | 291 | 9.66 s, 30.6 s | | |
| quad@props/quad/trimmed.rs:3513 | none | 483 | 51 | 155 s | 55272534 | 35.6 ns | 198 ns | 314 ns | 798 ns | 8.82 | 22.4 | 0 ns, 0 ns | 0% | 3, 56.9 us |
| bisect@ssi/one_arc.rs:1436 | 4096 | 810688 | 0 | 31.3 s | 117 | 1.35 us | 4.47 us | 12.8 us | 440 us | 9.51 | 326 | 18.3 ms, 52.6 ms | 0% | 0, 0 ns |
| … 16 and more | | 31825 | | | | 3.7 us | 4.61 us | 8.12 us | 21.8 us | 2.19 | 5.9 | 18.9 ms, 33.3 ms | | |
| offset_fit | 16384 | 10 | 3 | 29.9 s | 12576 | 624 us | 935 us | 1.19 ms | 1.23 ms | 1.91 | 1.97 | 15.3 s, 19.5 s | 0% | 0, 0 ns |
| bisect@curve_face/spline_face.rs:1109 | 4097 | 201 | 6 | 27 s | 4097 | 165 us | 213 us | 418 us | 2.48 ms | 2.54 | 15 | 873 ms, 1.71 s | 0% | 0, 0 ns |
| … 16 and more | | 189 | | | | 164 us | 207 us | 418 us | 849 us | 2.55 | 5.18 | 846 ms, 1.71 s | | |
| bisect@ssi/one_arc.rs:276 | 4096 | 93136 | 0 | 23.4 s | 27 | 91.6 us | 207 us | 386 us | 2.73 ms | 4.22 | 29.8 | 848 ms, 1.58 s | 0% | 0, 0 ns |
| … 16 and more | | 252 | | | | 100 us | 147 us | 236 us | 396 us | 2.36 | 3.95 | 602 ms, 968 ms | | |
| bisect@ssi/four.rs:1132 | 16376 | 373 | 0 | 22.2 s | 16376 | 306 us | 382 us | 487 us | 645 us | 1.59 | 2.11 | 6.26 s, 7.97 s | 0% | 0, 0 ns |
| … 63 and more | | 8 | | | | 278 us | 395 us | 446 us | 457 us | 1.6 | 1.64 | 6.47 s, 7.3 s | | |
| quad@props/quad/rotational.rs:2180 | 64000000 | 432 | 121 | 18.2 s | 4840650 | 34.5 ns | 189 ns | 302 ns | 4.28 us | 8.77 | 124 | 12.1 s, 19.3 s | 0% | 0, 0 ns |
| … 250000 and more | | 86 | | | | 160 ns | 201 ns | 302 ns | 404 ns | 1.88 | 2.52 | 12.9 s, 19.3 s | | |
| bisect@curves/on_carrier.rs:1057 | 4096 | 816048 | 9010 | 13.7 s | 4096 | 42.3 ns | 53.6 ns | 142 ns | 175 us | 3.35 | 4.14e+03 | 220 us, 580 us | 0% | 0, 0 ns |
| … 16 and more | | 797486 | | | | 42.2 ns | 53 ns | 138 ns | 175 us | 3.26 | 4.15e+03 | 217 us, 564 us | | |
| quad@props/quad/trimmed.rs:7885 | 18446744073709551615 | 252 | 0 | 10.3 s | 26195 | 3.01 us | 3.33 us | 5.27 us | 6 us | 1.75 | 1.99 | 6.15e+13 s, 9.72e+13 s | 0% | 0, 0 ns |
| counter@ssi/certify.rs:1339 | 4096 | 292 | 0 | 10.1 s | 3434 | 457 ns | 39.1 us | 330 us | 747 us | 723 | 1.64e+03 | 160 ms, 1.35 s | 0% | 1587, 13 s |
| … 16 and more | | 185 | | | | 284 ns | 41.9 us | 344 us | 487 us | 1.21e+03 | 1.72e+03 | 171 ms, 1.41 s | | |
| counter@carrier_image.rs:1135 | 24 | 547 | 36 | 9.94 s | 24 | 402 us | 1.57 ms | 4.66 ms | 1.57 s | 11.6 | 3.91e+03 | 37.8 ms, 112 ms | 100% | 958, 3.77 s |
| … 8 and more | | 41 | | | | 192 us | 340 us | 1.59 ms | 3.76 ms | 8.28 | 19.6 | 8.17 ms, 38.1 ms | | |
| counter@carrier_image.rs:1136 | 4096 | 492 | 2 | 9.84 s | 3418 | 64.2 us | 105 us | 300 us | 5.97 ms | 4.68 | 93 | 430 ms, 1.23 s | 0% | 1013, 3.88 s |
| … 16 and more | | 442 | | | | 65.4 us | 106 us | 236 us | 5.44 ms | 3.61 | 83.2 | 434 ms, 966 ms | | |
| line_patch::CELL_VISITS | 16384 | 1253 | 1 | 9.73 s | 16385 | 141 us | 960 us | 3.82 ms | 15 ms | 27.1 | 107 | 15.7 s, 62.5 s | 0% | 0, 0 ns |
| … 64 and more | | 82 | | | | 23.5 us | 29.4 us | 44.4 us | 153 us | 1.89 | 6.49 | 482 ms, 727 ms | | |
| bisect@curve_pair/pose/window.rs:546 | 4096 | 15664 | 247 | 9.23 s | 4096 | 631 ns | 6.04 us | 36.9 us | 18.8 ms | 58.5 | 2.97e+04 | 24.7 ms, 151 ms | 77% | 0, 0 ns |
| … 16 and more | | 3169 | | | | 1.37 us | 2 us | 6.46 us | 4.56 ms | 4.72 | 3.33e+03 | 8.2 ms, 26.5 ms | | |
| bisect@ssi/four.rs:452 | 4096 | 1239 | 0 | 7.51 s | 3223 | 64.4 us | 90.4 us | 514 us | 752 us | 7.99 | 11.7 | 370 ms, 2.11 s | 0% | 0, 0 ns |
| … 16 and more | | 191 | | | | 319 us | 379 us | 538 us | 644 us | 1.69 | 2.02 | 1.55 s, 2.2 s | | |
| quad@props/quad/run.rs:788 | none | 21 | 13 | 4.73 s | 7600320 | 686 ns | 4.97 us | 19.9 us | 95.2 us | 29 | 139 | 0 ns, 0 ns | 0% | 0, 0 ns |
| quad@props/quad/trimmed.rs:8097 | 18446744073709551615 | 2 | 0 | 2.5 s | 246796 | 5.66 us | 7.46 us | 9.27 us | 9.27 us | 1.64 | 1.64 | 1.38e+14 s, 1.71e+14 s | 0% | 2, 298 us |
| spline_incidence::CELL_VISITS | 4096 | 3412 | 286 | 2.23 s | 4097 | 972 ns | 1.41 us | 13.2 us | 151 us | 13.6 | 156 | 5.77 ms, 54.2 ms | 0% | 0, 0 ns |
| … 16 and more | | 3279 | | | | 972 ns | 1.41 us | 12.2 us | 151 us | 12.6 | 156 | 5.76 ms, 50.1 ms | | |
| bisect@curve_face/composite/walk.rs:502 | 4097 | 11377 | 0 | 1.83 s | 55 | 977 ns | 8.74 us | 56 us | 5.15 ms | 57.3 | 5.27e+03 | 35.8 ms, 229 ms | 0% | 0, 0 ns |
| … 16 and more | | 3805 | | | | 1.47 us | 5.05 us | 21.8 us | 109 us | 14.8 | 74.5 | 20.7 ms, 89.1 ms | | |
| bisect@half_angle.rs:1553 | 4112 | 24445 | 271 | 1.33 s | 4112 | 300 ns | 677 ns | 1.41 us | 107 us | 4.7 | 358 | 2.79 ms, 5.8 ms | 0% | 0, 0 ns |
| … 16 and more | | 16536 | | | | 299 ns | 538 ns | 1.36 us | 107 us | 4.55 | 359 | 2.21 ms, 5.6 ms | | |
| bisect@pair_section/spline_implicit/sweep.rs:492 | 200000 | 535 | 0 | 1.18 s | 56 | 182 us | 427 us | 637 us | 830 us | 3.5 | 4.56 | 85.5 s, 127 s | 0% | 0, 0 ns |
| bisect@pcurve_cache/projected.rs:2811 | 2097151 | 88885 | 0 | 990 ms | 41 | 2.77 us | 5.33 us | 16.4 us | 1.11 ms | 5.91 | 402 | 11.2 s, 34.4 s | 0% | 0, 0 ns |
| counter@pair_section/spline_implicit/cells.rs:927 | 2048 | 10 | 0 | 957 ms | 11264 | 45.8 us | 58.6 us | 105 us | 105 us | 2.3 | 2.3 | 120 ms, 215 ms | 0% | 123, 10.9 ms |
| bisect@curve_pair/walk.rs:1666 | 4097 | 1620 | 158 | 632 ms | 4097 | 194 ns | 1.25 us | 2.02 us | 1.39 ms | 10.4 | 7.16e+03 | 5.12 ms, 8.27 ms | 0% | 0, 0 ns |
| … 16 and more | | 1326 | | | | 184 ns | 1.24 us | 1.93 us | 1.39 ms | 10.5 | 7.58e+03 | 5.06 ms, 7.91 ms | | |
| bisect@curve_pair/beside.rs:123 | 4097 | 45 | 1 | 501 ms | 4097 | 13.6 us | 22.3 us | 54 us | 342 us | 3.97 | 25.2 | 91.3 ms, 221 ms | 99% | 0, 0 ns |
| … 16 and more | | 41 | | | | 13.4 us | 21.9 us | 39.1 us | 58.3 us | 2.91 | 4.34 | 89.8 ms, 160 ms | | |
| bisect@curve_pair/beside.rs:258 | 4097 | 38969 | 0 | 347 ms | 56 | 328 ns | 427 ns | 553 ns | 403 us | 1.68 | 1.23e+03 | 1.75 ms, 2.27 ms | 0% | 0, 0 ns |
| … 16 and more | | 27600 | | | | 325 ns | 414 ns | 513 ns | 3.23 us | 1.58 | 9.94 | 1.7 ms, 2.1 ms | | |
| counter@ssi/certify.rs:2200 | 2048 | 21 | 0 | 276 ms | 3840 | 11 us | 45.6 us | 96.4 us | 97.2 us | 8.75 | 8.83 | 93.4 ms, 197 ms | 0% | 534, 53.9 ms |
| counter@edge_wedge.rs:1193 | 64 | 16 | 0 | 273 ms | 56 | 725 us | 1.19 ms | 3.85 ms | 16 ms | 5.32 | 22.1 | 76.2 ms, 247 ms | 0% | 8, 159 ms |
| bisect@curve_pair/beside.rs:277 | 4097 | 13273 | 0 | 144 ms | 95 | 192 ns | 202 ns | 259 ns | 38.3 us | 1.35 | 199 | 829 us, 1.06 ms | 0% | 0, 0 ns |
| … 16 and more | | 13083 | | | | 192 ns | 202 ns | 258 ns | 1.33 us | 1.34 | 6.94 | 829 us, 1.06 ms | | |
| bisect@pair_section/spline_implicit/sides.rs:103 | 200000 | 147 | 0 | 143 ms | 53 | 45.7 us | 257 us | 323 us | 381 us | 7.06 | 8.33 | 51.5 s, 64.6 s | 0% | 0, 0 ns |
| bisect@curve_pair/beside.rs:345 | 4097 | 67 | 0 | 134 ms | 2766 | 1.03 us | 7.96 us | 12.3 us | 20.9 us | 11.9 | 20.3 | 32.6 ms, 50.4 ms | 97% | 0, 0 ns |
| … 16 and more | | 35 | | | | 6.42 us | 7.94 us | 12.3 us | 14.3 us | 1.92 | 2.22 | 32.5 ms, 50.4 ms | | |
| bisect@pair_section/ruling.rs:3453 | 4636736 | 62 | 0 | 71.7 ms | 1648 | 3.57 us | 7.94 us | 11 us | 11.4 us | 3.08 | 3.2 | 36.8 s, 51 s | 0% | 0, 0 ns |
| bisect@curve_face/carrier_distance.rs:1250 | 64 | 15527 | 0 | 22.4 ms | 32 | 95.2 ns | 156 ns | 464 ns | 35.1 us | 4.87 | 368 | 10 us, 29.7 us | 0% | 0, 0 ns |
| … 8 and more | | 3758 | | | | 91.9 ns | 99.5 ns | 144 ns | 9.83 us | 1.56 | 107 | 6.37 us, 9.2 us | | |
| bisect@pcurve_cache/projected.rs:4728 | 268435448 | 144 | 0 | 14.6 ms | 282 | 157 ns | 970 ns | 2.29 us | 3.85 us | 14.5 | 24.5 | 260 s, 614 s | 0% | 0, 0 ns |
| bisect@ssi/four.rs:568 | 513 | 45177 | 0 | 12.5 ms | 24 | 68.6 ns | 118 ns | 203 ns | 20.8 us | 2.96 | 304 | 60.6 us, 104 us | 0% | 0, 0 ns |
| … 8 and more | | 337 | | | | 65.9 ns | 93 ns | 148 ns | 301 ns | 2.24 | 4.57 | 47.7 us, 75.8 us | | |
| counter@pair_section/ruling.rs:2103 | 32769 | 26 | 0 | 9.35 ms | 96 | 504 ns | 811 ns | 2.18 us | 75.5 us | 4.33 | 150 | 26.6 ms, 71.5 ms | 0% | 0, 0 ns |
| bisect@curve_pair/pose/window.rs:516 | 4096 | 30 | 0 | 199 us | 5 | 1.86 us | 4.02 us | 14.9 us | 17.1 us | 8.03 | 9.19 | 16.5 ms, 61.1 ms | 87% | 0, 0 ns |
| bisect@ssi/section.rs:509 | 400001 | 17 | 0 | 37.6 us | 1 | 1.11 us | 1.78 us | 2.91 us | 8.49 us | 2.61 | 7.63 | 712 ms, 1.16 s | 0% | 10, 2.85 us |
| quad@props/quad/rotational.rs:2415 | 64000000 | 4 | 0 | 11.2 us | 3100 | 0.298 ns | 0.392 ns | 2.54 ns | 2.54 ns | 8.51 | 8.51 | 25.1 ms, 162 ms | 0% | 0, 0 ns |

bisect@ssi/exhaust.rs:920
   least      128 ns a step, 1 steps, 128 ns, -, [(ParamSpan, u32)] pair_section::spline_implicit::side_rows::a_side_or_corner_approach_within_the_band_escalates {'roots': 1}
   most       836 ms a step, 5 steps, 4.18 s, -, [(UvRect, u32)] pair_section::spline_implicit::faces::rows::the_hard_loops_that_run_long_decline {'roots': 1}
   longest    105 us a step, 57259 steps, 6.02 s, -, [(PairCell, u32)] ssi::pair::r2_ellipse_rows::r2_a_loop_inside_the_first_cover_is_traced {'roots': 1}
quad@props/quad/trimmed.rs:3513
   least     14.2 ns a step, 18200 steps, 259 us, floor, [] props::quad::trimmed::tests::every_call_ends_within_its_budget {}
   most       798 ns a step, 774280 steps, 618 ms, floor, [] props::quad::trimmed::iso_rows::a_fine_ask_is_met_where_the_sides_are_straight {}
   longest    304 ns a step, 55272534 steps, 16.8 s, cap, [] props::quad::trimmed::tests::a_whole_budget_on_a_dense_image_goes_to_the_face {}
bisect@ssi/one_arc.rs:1436
   least      172 ns a step, 1 steps, 172 ns, -, [(Box3, usize)] pair_section::wiring::the_witnessless_matching_is_not_first_fit {'roots': 1}
   most       440 us a step, 1 steps, 440 us, -, [(Box3, usize)] pair_section::wiring::the_witnessless_matching_is_not_first_fit {'roots': 1}
   longest    394 us a step, 9 steps, 3.55 ms, -, [(Box3, usize)] pair_section::wiring::the_cylinder_sphere_coverage_keeps_its_headroom {'roots': 1}
offset_fit
   least      623 us a step, 236 steps, 147 ms, answer, [f64] offset_fit::tests::a_uniformly_scaled_face_certifies_as_the_unit_face {'peak_cap': 2304, 'rounds': 4, 'peak': 143}
   most      1.23 ms a step, 12576 steps, 15.4 s, answer, [f64] offset_fit::traced_rounds::the_never_finite_fits_last_admitted_round_is_the_first_to_bound_a_cell {'peak_cap': 9216, 'rounds': 8, 'peak': 5353}
   longest   1.23 ms a step, 12576 steps, 15.4 s, answer, [f64] offset_fit::traced_rounds::the_never_finite_fits_last_admitted_round_is_the_first_to_bound_a_cell {'peak_cap': 9216, 'rounds': 8, 'peak': 5353}
bisect@curve_face/spline_face.rs:1109
   least      139 us a step, 58 steps, 8.04 ms, -, [(Cell, Cell)] curve_face::spline_face::sector_rows::a_line_leaving_a_rim_tangent_and_away_from_the_face_is_cleared {'roots': 4}
   most      2.48 ms a step, 1 steps, 2.48 ms, -, [(Cell, Cell)] curve_face::spline_face::rows::a_meeting_at_an_end_of_the_span_is_the_ends {'roots': 1}
   longest    183 us a step, 4097 steps, 750 ms, cap, [(Cell, Cell)] curve_face::spline_face::review_6157_rows::review_6157_a_line_leaving_into_the_face_keeps_a_close_crossing {'roots': 1}
bisect@ssi/one_arc.rs:276
   least     26.8 us a step, 1 steps, 26.8 us, -, [(f64, f64, usize)] locus_certificate::tests::one_proof_on_a_spline_wall_serves_every_piece_of_its_net {'roots': 1}
   most      2.73 ms a step, 1 steps, 2.73 ms, -, [(f64, f64, usize)] ssi::certify::tests::a_limb_three_refusal_on_the_chart_lane_is_not_located {'roots': 1}
   longest   1.71 ms a step, 5 steps, 8.54 ms, -, [(f64, f64, usize)] ssi::certify::tests::a_limb_three_refusal_on_the_chart_lane_is_not_located {'roots': 1}
bisect@ssi/four.rs:1132
   least      219 us a step, 11 steps, 2.41 ms, answer, [(f64, f64, u32)] ssi::pair::r2_line_rows::a_second_branch_within_the_floor_cover_refuses_as_unread {'roots': 8}
   most       645 us a step, 8 steps, 5.16 ms, -, [(f64, f64, u32)] ssi::apart::rows::a_side_at_the_high_end_reads_as_one_at_the_low_end {'roots': 8}
   longest    418 us a step, 16376 steps, 6.84 s, -, [(f64, f64, u32)] ssi::apart::rows::a_loop_in_the_gap_of_the_two_sides_clears_to_eps_alone {'roots': 8}
quad@props/quad/rotational.rs:2180
   least     1.31 ns a step, 322710 steps, 423 us, cap, [] props::quad::rotational::swap_rows::sphere::a_disc_by_the_pole_measures_at_every_round_on_one_span_or_many {}
   most      4.28 us a step, 192 steps, 821 us, floor, [] props::quad::rotational::swap_rows::a_far_face_holds_its_closed_form {}
   longest    175 ns a step, 4840650 steps, 849 ms, open, [] props::quad::rotational::swap_rows::sphere::a_disc_by_the_pole_measures_at_every_round_on_one_span_or_many {}
bisect@curves/on_carrier.rs:1057
   least     32.3 ns a step, 76 steps, 2.45 us, answer, [(f64, f64)] curve_pair::order_rows::a_near_miss_in_the_gap_beside_no_meeting_escalates {'roots': 1}
   most       175 us a step, 31 steps, 5.43 ms, answer, [(Sym<Interval>, Sym<Interval>)] curve_pair::two_arc_rows::what_a_wide_box_says_is_every_members_answer {'roots': 1}
   longest   14.8 us a step, 2292 steps, 34 ms, answer, [(Sym<Interval>, Sym<Interval>)] curve_pair::parallel_margin_rows::the_parallel_argument_starts_at_the_offsets_own_threshold {'roots': 1}
quad@props/quad/trimmed.rs:7885
   least     2.72 us a step, 25220 steps, 68.5 ms, -, [] props::quad::trimmed::tests::folded_polygons_areas_are_held {}
   most         6 us a step, 8081 steps, 48.5 ms, -, [] props::quad::trimmed::tests::folded_polygons_areas_are_held {}
   longest    5.6 us a step, 22482 steps, 126 ms, -, [] props::quad::trimmed::tests::a_folded_polygon_turns_no_area_over {}
counter@ssi/certify.rs:1339
   least     76.4 ns a step, 3071 steps, 235 us, -, [] pcurve_cache::limb_bound_rows::limb_twos_bound_is_over_the_true_distance {}
   most       747 us a step, 2 steps, 1.49 ms, -, [] pcurve_cache::limb_bound_rows::limb_twos_bound_is_over_the_true_distance {}
   longest   96.9 us a step, 3071 steps, 298 ms, -, [] pcurve_cache::limb_bound_rows::limb_twos_bound_is_over_the_true_distance {}
counter@carrier_image.rs:1135
   least      183 us a step, 24 steps, 4.39 ms, cap, [] pcurve_cache::carrier_image_rows::a_line_overrunning_an_open_side_is_pressed_against_it_within_the_band {}
   most       1.57 s a step, 1 steps, 1.57 s, -, [] pcurve_cache::carrier_image_rows::a_carrier_off_a_fold_tip_is_refused_at_the_walls_distance {}
   longest    294 ms a step, 7 steps, 2.06 s, -, [] pcurve_cache::carrier_image_rows::a_path_with_more_corners_than_the_image_holds_knots_is_out_of_knots {}
counter@carrier_image.rs:1136
   least     36.8 us a step, 64 steps, 2.35 ms, -, [] pair_section::spline_implicit::rest_rows::an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2 {}
   most      5.97 ms a step, 3 steps, 17.9 ms, -, [] pair_section::spline_implicit::node_rows::a_touch_beside_an_arc_is_listed_with_it {}
   longest    602 us a step, 3418 steps, 2.06 s, cap, [] pcurve_cache::carrier_image_rows::a_path_with_more_corners_than_the_image_holds_knots_is_out_of_knots {}
line_patch::CELL_VISITS
   least     20.8 us a step, 21 steps, 437 us, -, [Interval] curve_face::line_patch::rows::a_boxs_crossings_are_every_members {}
   most        15 ms a step, 1 steps, 15 ms, -, [Interval] curve_face::line_patch::rows::a_boxs_crossings_are_every_members {}
   longest    153 us a step, 16385 steps, 2.5 s, cap, [f64] curve_face::line_patch::rows::a_walk_along_a_touch_that_runs_out_of_cells_says_so {}
bisect@curve_pair/pose/window.rs:546
   least      216 ns a step, 1 steps, 216 ns, -, [(f64, f64)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 1}
   most      18.8 ms a step, 1 steps, 18.8 ms, -, [(Sym<Interval>, Sym<Interval>)] curve_pair::either_way_rows::a_turned_rim_and_its_meridian_leave_one_record_by_either_way {'roots': 1}
   longest   2.25 ms a step, 287 steps, 645 ms, -, [(Interval, Interval)] curve_pair::arc_held_rows::two_thin_far_arc_held_ellipses_across_planes_meet {'roots': 1}
bisect@ssi/four.rs:452
   least     32.8 us a step, 1 steps, 32.8 us, -, [(Box4, usize)] pcurve_cache::across_seam_rows::an_edge_across_a_seam_certifies_on_two_nets {'roots': 1}
   most       752 us a step, 1 steps, 752 us, -, [(Box4, usize)] ssi::pair::r2_ellipse_rows::r2_a_loop_inside_the_first_cover_is_traced {'roots': 1}
   longest    398 us a step, 3223 steps, 1.28 s, -, [(Box4, usize)] ssi::pair::r2_ellipse_rows::r2_a_loop_inside_the_first_cover_is_traced {'roots': 1}
quad@props/quad/run.rs:788
   least      277 ns a step, 3495040 steps, 967 ms, open, [] props::quad::rational::tests::rational_patch_encloses_the_reparameterized_square {}
   most      95.2 us a step, 1856 steps, 177 ms, open, [] props::quad::rational::tests::a_raised_quarter_cylinder_brackets_the_closed_form {}
   longest    345 ns a step, 7600320 steps, 2.62 s, cap, [] props::quad::patch::tests::a_never_accepted_face_stops_at_its_cumulative_wall {}
quad@props/quad/trimmed.rs:8097
   least     5.66 us a step, 37719 steps, 213 ms, -, [] props::quad::trimmed::tests::a_level_whose_polygon_refuses_leaves_the_area_read {}
   most      9.27 us a step, 246796 steps, 2.29 s, -, [] props::quad::trimmed::tests::a_level_whose_polygon_refuses_leaves_the_area_read {}
   longest   9.27 us a step, 246796 steps, 2.29 s, -, [] props::quad::trimmed::tests::a_level_whose_polygon_refuses_leaves_the_area_read {}
spline_incidence::CELL_VISITS
   least      469 ns a step, 20 steps, 9.38 us, -, [f64] pcurve_cache::spline_incidence::rows::a_samples_floor_is_below_a_chart_points_distance {}
   most       151 us a step, 73 steps, 11 ms, -, [Interval] pcurve_cache::spline_incidence::rows::a_samples_floor_is_below_a_chart_points_distance {}
   longest   63.6 us a step, 179 steps, 11.4 ms, -, [Interval] pcurve_cache::spline_incidence::rows::a_samples_floor_is_below_a_chart_points_distance {}
bisect@curve_face/composite/walk.rs:502
   least      384 ns a step, 1 steps, 384 ns, -, [Piece<f64>] curve_face::composite::member_rows::a_box_of_slides_answers_as_every_member {'roots': 1}
   most      5.15 ms a step, 1 steps, 5.15 ms, -, [Piece<f64>] curve_face::composite::crossing_parameter_rows::a_composite_past_the_range_is_refused_and_never_clear {'roots': 1}
   longest   5.15 ms a step, 1 steps, 5.15 ms, -, [Piece<f64>] curve_face::composite::crossing_parameter_rows::a_composite_past_the_range_is_refused_and_never_clear {'roots': 1}
bisect@half_angle.rs:1553
   least      122 ns a step, 16 steps, 1.95 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] half_angle::review_5993_recut_rows::review_5993_recut_never_certifies_a_wrong_count {'roots': 16}
   most       107 us a step, 18 steps, 1.93 ms, answer, [(((Interval, Sign), (Interval, Sign)), Wanting)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 16}
   longest   77.2 us a step, 60 steps, 4.63 ms, -, [(((Interval, Sign), (Interval, Sign)), Wanting)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 16}
bisect@pair_section/spline_implicit/sweep.rs:492
   least     12.7 us a step, 56 steps, 713 us, answer, [UvRect] pair_section::spline_implicit::faces::rows::a_loop_at_a_pole_a_crown_or_an_apex_declines {'roots': 1}
   most       830 us a step, 3 steps, 2.49 ms, -, [UvRect] pair_section::spline_implicit::faces::implicit_rows::a_loop_across_a_seam_a_pole_or_an_apex_declines {'roots': 3}
   longest    498 us a step, 21 steps, 10.5 ms, -, [UvRect] pair_section::spline_implicit::faces::implicit_rows::a_loop_across_a_seam_a_pole_or_an_apex_declines {'roots': 3}
bisect@pcurve_cache/projected.rs:2811
   least      729 ns a step, 1 steps, 729 ns, -, [(f64, f64, u32)] pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual {'roots': 1}
   most      1.11 ms a step, 1 steps, 1.11 ms, -, [(f64, f64, u32)] pcurve_cache::by_turn_rows::a_dropped_first_reading_leaves_no_decision_at_sym {'roots': 1}
   longest    654 us a step, 3 steps, 1.96 ms, -, [(f64, f64, u32)] pcurve_cache::by_turn_rows::a_record_holds_the_end_its_check_decided_on {'roots': 1}
counter@pair_section/spline_implicit/cells.rs:927
   least       41 us a step, 64 steps, 2.62 ms, -, [] pair_section::spline_implicit::cells::rows::the_work_bound_grows_with_the_sections_first_reading {}
   most       105 us a step, 115 steps, 12.1 ms, -, [] pair_section::spline_implicit::node_rows::a_node_pair_carries_however_it_is_turned {}
   longest     55 us a step, 11264 steps, 620 ms, -, [] pair_section::spline_implicit::cells::rows::the_work_bound_grows_with_the_sections_first_reading {}
bisect@curve_pair/walk.rs:1666
   least      115 ns a step, 87 steps, 9.97 us, -, [(Piece<f64>, Piece<f64>)] curve_pair::meet_oracle::the_closed_forms_agree_with_the_walk_outside_the_band {'roots': 1}
   most      1.39 ms a step, 63 steps, 87.7 ms, -, [(Piece<Sym<Interval>>, Piece<Sym<Interval>>)] curve_pair::one_spline_rows::a_boxed_rail_meets_the_edge_it_ends_on_at_a_cost_its_pieces_set {'roots': 1}
   longest   1.39 ms a step, 63 steps, 87.7 ms, -, [(Piece<Sym<Interval>>, Piece<Sym<Interval>>)] curve_pair::one_spline_rows::a_boxed_rail_meets_the_edge_it_ends_on_at_a_cost_its_pieces_set {'roots': 1}
bisect@curve_pair/beside.rs:123
   least     10.7 us a step, 205 steps, 2.19 ms, -, [((f64, f64), [bool; 2])] curve_pair::meet_rows::two_spans_side_by_side_past_the_walks_budget_are_not_shown_apart {'roots': 1}
   most       342 us a step, 6 steps, 2.05 ms, answer, [((f64, f64), [bool; 2])] curve_pair::meet_rows::two_spans_stand_apart_past_a_shared_end {'roots': 1}
   longest   25.8 us a step, 3629 steps, 93.6 ms, -, [((f64, f64), [bool; 2])] curve_pair::meet_rows::spans_near_a_turn_stand_apart_past_their_end {'roots': 1}
bisect@curve_pair/beside.rs:258
   least      158 ns a step, 1 steps, 158 ns, -, [(f64, f64)] curve_pair::meet_rows::two_spans_side_by_side_past_the_walks_budget_are_not_shown_apart {'roots': 1}
   most       403 us a step, 2 steps, 806 us, answer, [(f64, f64)] curve_pair::meet_rows::spans_near_a_turn_stand_apart_past_their_end {'roots': 1}
   longest    403 us a step, 2 steps, 806 us, answer, [(f64, f64)] curve_pair::meet_rows::spans_near_a_turn_stand_apart_past_their_end {'roots': 1}
counter@ssi/certify.rs:2200
   least     10.9 us a step, 2016 steps, 21.9 ms, -, [] ssi::certify::tests::a_pair_that_never_becomes_a_graph_refuses_naming_the_covers_stop {}
   most      97.2 us a step, 40 steps, 3.89 ms, -, [] pair_section::wiring::a_halved_cover_is_the_chain_its_readers_bank {}
   longest   11.6 us a step, 3840 steps, 44.7 ms, -, [] ssi::certify::tests::a_pair_that_never_becomes_a_graph_refuses_naming_the_covers_stop {}
counter@edge_wedge.rs:1193
   least      611 us a step, 56 steps, 34.2 ms, -, [] edge_wedge::tests::a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn {}
   most        16 ms a step, 5 steps, 80.1 ms, -, [] edge_wedge::tests::a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn {}
   longest   4.04 ms a step, 24 steps, 96.8 ms, -, [] edge_wedge::tests::a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn {}
bisect@curve_pair/beside.rs:277
   least      170 ns a step, 1 steps, 170 ns, -, [(f64, f64)] curve_pair::meet_rows::two_spans_side_by_side_past_the_walks_budget_are_not_shown_apart {'roots': 1}
   most      38.3 us a step, 1 steps, 38.3 us, -, [(f64, f64)] curve_pair::meet_rows::two_spans_side_by_side_past_the_walks_budget_are_not_shown_apart {'roots': 1}
   longest   1.33 us a step, 57 steps, 76.1 us, answer, [(f64, f64)] curve_pair::meet_rows::two_spans_stand_apart_past_a_shared_end {'roots': 1}
bisect@pair_section/spline_implicit/sides.rs:103
   least       33 us a step, 1 steps, 33 us, -, [(f64, f64)] pair_section::spline_implicit::side_rows::a_side_or_corner_approach_within_the_band_escalates {'roots': 1}
   most       381 us a step, 1 steps, 381 us, -, [(f64, f64)] pair_section::spline_implicit::side_rows::no_drawn_side_approach_within_the_band_is_the_certified_empty {'roots': 1}
   longest    256 us a step, 21 steps, 5.37 ms, -, [(f64, f64)] pair_section::spline_implicit::side_rows::no_drawn_side_approach_within_the_band_is_the_certified_empty {'roots': 1}
bisect@curve_pair/beside.rs:345
   least      470 ns a step, 1 steps, 470 ns, -, [(f64, f64)] curve_pair::meet_rows::two_spans_stand_apart_past_a_shared_end {'roots': 1}
   most      20.9 us a step, 1 steps, 20.9 us, answer, [(f64, f64)] curve_pair::meet_rows::two_spans_stand_apart_past_a_shared_end {'roots': 1}
   longest    8.8 us a step, 2766 steps, 24.3 ms, answer, [(f64, f64)] curve_pair::meet_rows::spans_near_a_turn_stand_apart_past_their_end {'roots': 1}
bisect@pair_section/ruling.rs:3453
   least     2.76 us a step, 70 steps, 193 us, answer, [(f64, f64, u32)] pair_section::wiring::the_cylinder_sphere_coverage_keeps_its_headroom {'roots': 64}
   most      11.4 us a step, 64 steps, 731 us, -, [(f64, f64, u32)] pair_section::wiring::a_doubled_ring_is_caught {'roots': 64}
   longest     11 us a step, 1648 steps, 18.1 ms, -, [(f64, f64, u32)] pair_section::ruling::tests::the_coverage_reads_a_cones_rulings {'roots': 64}
bisect@curve_face/carrier_distance.rs:1250
   least     77.1 ns a step, 1 steps, 77.1 ns, -, [(f64, f64)] curve_pair::end_rule_rows::each_stretch_about_a_gap_has_its_meeting {'roots': 1}
   most      35.1 us a step, 1 steps, 35.1 us, -, [(Interval, Interval)] curve_face::composite::member_rows::a_box_of_slides_answers_as_every_member {'roots': 1}
   longest   8.31 us a step, 18 steps, 150 us, -, [(Interval, Interval)] curve_face::composite::member_rows::a_box_of_slides_answers_as_every_member {'roots': 18}
bisect@pcurve_cache/projected.rs:4728
   least      151 ns a step, 164 steps, 24.8 us, -, [(f64, f64, u32)] pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual {'roots': 8}
   most      3.85 us a step, 8 steps, 30.8 us, -, [(Interval, Interval, u32)] pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual {'roots': 8}
   longest    2.2 us a step, 250 steps, 551 us, -, [(Interval, Interval, u32)] pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual {'roots': 8}
bisect@ssi/four.rs:568
   least     28.6 ns a step, 1 steps, 28.6 ns, answer, [Box4] ssi::pair::tests::a_clean_crossing_on_a_side_is_isolated {'roots': 1}
   most      20.8 us a step, 1 steps, 20.8 us, answer, [Box4] ssi::pair::r2_ellipse_rows::r2_a_loop_inside_the_first_cover_is_traced {'roots': 1}
   longest   15.2 us a step, 3 steps, 45.6 us, answer, [Box4] ssi::apart::rows::a_loop_in_the_gap_of_the_two_sides_clears_to_eps_alone {'roots': 1}
counter@pair_section/ruling.rs:2103
   least      451 ns a step, 46 steps, 20.8 us, -, [] pair_section::wiring::a_doubled_loop_among_witnessless_components_is_a_desync {}
   most      75.5 us a step, 96 steps, 7.25 ms, -, [] pair_section::wiring::a_count_the_march_disagrees_with_refuses {}
   longest   75.5 us a step, 96 steps, 7.25 ms, -, [] pair_section::wiring::a_count_the_march_disagrees_with_refuses {}
bisect@curve_pair/pose/window.rs:516
   least     1.84 us a step, 1 steps, 1.84 us, -, [(Interval, Interval)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 1}
   most      17.1 us a step, 1 steps, 17.1 us, -, [(Interval, Interval)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 1}
   longest   17.1 us a step, 1 steps, 17.1 us, -, [(Interval, Interval)] curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way {'roots': 1}
bisect@ssi/section.rs:509
   least     1.05 us a step, 1 steps, 1.05 us, answer, [Vec<Interval>] pair_section::spline_implicit::sweep::rows_review::rereview_a_thin_wall_within_the_band_is_never_cleared {'roots': 1}
   most      8.49 us a step, 1 steps, 8.49 us, answer, [Vec<Interval>] ssi::boundary::tests::a_planes_partial_reads_one_derivative_box_per_reading {'roots': 1}
   longest   8.49 us a step, 1 steps, 8.49 us, answer, [Vec<Interval>] ssi::boundary::tests::a_planes_partial_reads_one_derivative_box_per_reading {'roots': 1}
quad@props/quad/rotational.rs:2415
   least    0.298 ns a step, 3100 steps, 924 ns, open, [] props::quad::rotational::swap_rows::sphere::the_poles_a_face_holds_say_which_side_of_its_loops_it_lies_on {}
   most      2.54 ns a step, 3100 steps, 7.86 us, open, [] props::quad::rotational::swap_rows::sphere::the_poles_a_face_holds_say_which_side_of_its_loops_it_lies_on {}
   longest   2.54 ns a step, 3100 steps, 7.86 us, open, [] props::quad::rotational::swap_rows::sphere::the_poles_a_face_holds_say_which_side_of_its_loops_it_lies_on {}
questions that charged nothing, of caps that no question above was charged to:
