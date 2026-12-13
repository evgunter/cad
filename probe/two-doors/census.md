# Census of scalar crossings at 4cc574df47 + fbb9839a3e (boxfinish/body-scalar-map head)

Swept: `crates/ demos/ tools/ benches/ interval-transcendentals/` (all doc-gate roots), `*.rs`,
patterns `\b(try_)?map_scalar(_on)?\(`, `\bvalue_view\(`, `::view::<`, `OverScalar`,
`\bcrossed_to\(`, `scalar_map::mapped\(`; comment lines and the defining `fn` lines dropped.
Test context = `tests/`, any file reached through a `#[cfg(test)]`/`cfg(any(test, ..))` `mod x;`
(with `#[path]`), or after a file's first `#[cfg(test)] mod`; production sites then read by hand
(three the script called production are tests or test-support: moved below).

## Production (non-test) sites, classed

### Projection (dual -> base) — 29
- copy_out.rs:136,151,213,270,277 (MapScalar::crossed_to at ValueChannel); 435,436 (stored_differences, debug)
- value_view() x22: topo face_normal:730 region:592,1248 spline_region:156,216 torus_region:505
  ring_path:846,1067 spline_trim:939,1324 one_record:429,525 solid_contain:1149 ruled_region:755
  boolean/face_reading:622(x2),656; geom-brep curve_face/pose:590,592 store:354(x2)
  carrier_distance:568,569,604(x2)
- internals: geom/places.rs:131-149 (OverScalar macro), geom-core sym.rs:5408/5480 (SymOf)

### Inclusion f64 -> Interval — 11
- topo offset_derive:1606; clearance:4691 (Body<f64> through certified_lift)
- mesh chords:328; step-import on_built:159,172, knot_split:403,583
- geom-brep pair_section:3145 (owed certificate-bound-fields-hold-limb-bounds-as-t), ssi/residual:128,
  pcurve_cache/speed:506; demos/tour examples/edge_cover_soundness:43

### Same-scalar carry — 4 (+ the isometry moves, which do not go through map_scalar)
- step-import signed_zero.rs:86,92,94 — f64->f64, -0 folded to +0 ("signed-zero fold")
- geom-brep pcurve_cache.rs:4002 — Interval->Interval through from_certified (a re-read of the net
  through its brackets for the memo key)

### Test-only / test-support in src — 3 (+ 798 under test cfg, below)
- geom-brep certify.rs:3718,3719 restate_carrier (feature test-support); sweep loft.rs:1932
  f64_body_held_as_points (cfg any(test,test-support)); geom-brep props/rational_rim.rs:680 (a #[test])

### Debt — 2
- sweep skin.rs:2458 `minted` (T::from_f64), geom-core rigid_motion.rs:1337 `squared_as_stated`
  (T::from_f64) — work/scalar/f64-data-left-lifted-when-the-built-at-t-unit-closed.md

### Other — 37
(a) generic `T: CertifiedBounds` -> Interval, `lift::Certified` / `Interval::from_certified` (T in
    f64, Interval, Probe, Sym<_>): an inclusion at f64, the identity at Interval — 22
  topo clearance:4495(x2),4840,5001,5236,5253; cell_region:122,379;
  props/quad_lane:124,160,632,651,932,2029; geom-brep carrier_net:128,131,154;
  pcurve_cache:3774,5331; intersect/section_bounds:793; curve_face/spline_face:319;
  props/quad/projected_edge:120
(b) generic `T: Bounds` -> Interval through `lift::Bracket` (T includes every Dual): geom
    curves/boxes.rs:163,166 — a dual's value read as an interval with no projection — 2
(c) T -> f64 narrowing reads (a point, an end, NaN where none) — 13
  topo clearance:6926,6929,6932 (stated_carrier: lower end, TryLift LowerEnd)
  geom-brep certify.rs:2988 (certified_chart_arm: point or NaN)
  ssi/certify.rs:2529,2537,3284 (chart_partner_form, node_ends: exact point or NaN)
  props/rational_rim.rs:483 (Interval -> lo)
  pcurve_cache.rs:4788,4790,4805,4808 (rendered: lo/hi strings, a memo key)
  sweep skin.rs:1446 (SectionLoop::channel: ProfileLoop<T> -> <f64> by value_channel)
  topo ring_path/spline_wall.rs:102 (shadow: V -> f64 by value_channel, V: Real<Value=V>)

### Door internals (go with the doors) — ~30
geom scalar_lift.rs, frame.rs, curves/{nurbs,periodic_nurbs,conic}.rs, surfaces/{approx,nurbs}.rs,
geom-core scalar_map.rs (generic impls + UnitVec3/RigidMotion leaves), geom-brep pcurve_cache/{rate,projected}.rs,
profile path/program.rs + lib.rs (ProfileLoop/Step/Target/ArcData), scalar-map-derive.

## Test-only: 798 map_scalar + 11 value_view + 9 view + 17 crossed_to, in 233 files
By lift argument (map_scalar): Stated(..) 332, Embed 143, Interval::* 80+17, T::from_f64/fixture 63,
a named lift 26, iv 15, Dual::* 17. By crate: geom-brep 433, geom 197, topo 96, sweep 37,
geom-core 31, profile 25, step-import 11, editor-core 4, demos/tour 1. Per file:
         27 crates/geom/src/cover/tests.rs
         25 crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs
         22 crates/topo/src/injective.rs
         21 crates/geom-brep/tests/chart_incidence.rs
         21 crates/geom-brep/src/pcurve_cache.rs
         19 crates/geom/src/curves.rs
         18 crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz.rs
         14 crates/geom-brep/tests/spline_pair_any_carrier.rs
         14 crates/geom-brep/src/edge_nurbs.rs
         13 crates/geom/src/surfaces.rs
         13 crates/geom-brep/tests/spline_pair_arc_rim.rs
         13 crates/geom-brep/src/pcurve_cache/analytic_image_rows.rs
         12 crates/geom-brep/src/pcurve_cache/placement_rows.rs
         12 crates/geom-brep/src/pcurve_cache/harmonic_sup_rows.rs
         11 crates/geom/tests/curves/nurbs_interval.rs
         11 crates/geom-brep/src/pcurve_cache/by_turn_rows.rs
         10 crates/step-import/tests/inst_review_probes.rs
          9 crates/geom/tests/surfaces/rect_enclosure.rs
          9 crates/geom/tests/curves/n1r2_lift_probes_interval.rs
          9 crates/geom-core/src/value_view.rs
          9 crates/geom-brep/src/pcurve_cache/closed_image_rows.rs
          9 crates/geom-brep/src/pcurve_cache/analytic_net_rows.rs
          8 crates/geom/tests/curves/n1r1_lift_probes.rs
          8 crates/geom-core/src/scalar_map.rs
          8 crates/geom-core/src/linalg/rigid_motion.rs
          8 crates/geom-brep/tests/pcurve_general.rs
          8 crates/geom-brep/tests/pcurve_cone_section.rs
          8 crates/geom-brep/tests/m5_pr12_circle_certificate.rs
          8 crates/geom-brep/src/within_band/rows.rs
          8 crates/geom-brep/src/pcurve_cache/line_incidence_rows.rs
          8 crates/geom-brep/src/pcurve_cache/general_climb_rows.rs
          8 crates/geom-brep/src/pcurve_cache/cylinder_line_rows.rs
          8 crates/geom-brep/src/curve_face/store_rows.rs
          7 crates/geom-brep/src/pcurve_cache/radial_pair_rows.rs
          7 crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected.rs
          7 crates/geom-brep/src/pcurve_cache/ellipse_lane_rows.rs
          7 crates/geom-brep/src/curve_face/composite/crossing_parameter_rows.rs
          6 crates/topo/src/spline_region_rows.rs
          6 crates/sweep/tests/self_intersection_proves_injectivity.rs
          6 crates/geom/tests/surfaces/value_views.rs
          6 crates/geom/src/curves/conic/door_rows.rs
          6 crates/geom-core/src/linalg/unit_vec.rs
          6 crates/geom-brep/src/pcurve_cache/spline_incidence/rows.rs
          5 crates/topo/src/clearance.rs
          5 crates/geom/tests/curves/n1r2_lift_probes.rs
          5 crates/geom/tests/curves/cover_box_against_the_whole_span_eval.rs
          5 crates/geom/tests/curves/accel_upper_bound.rs
          5 crates/geom/src/curves/conic.rs
          5 crates/geom-brep/tests/m5_pr9_tangent.rs
          5 crates/geom-brep/src/extent.rs
          5 crates/geom-brep/src/curve_pair/arc_held_rows.rs
          4 crates/sweep/tests/r1_lane0_e2e.rs
          4 crates/geom/tests/surfaces/review_m2_pr1_interval.rs
          4 crates/geom/tests/curves/swaying_corner_meter.rs
          4 crates/geom/src/curves/on_carrier/rows.rs
          4 crates/geom-brep/tests/an_iso_image_holds_its_line.rs
          4 crates/geom-brep/src/pcurve_cache/spline_incidence.rs
          4 crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected_searches.rs
          4 crates/geom-brep/src/pcurve_cache/cone_line_rows.rs
          4 crates/geom-brep/src/curve_face/door_reach_rows.rs
          3 crates/topo/tests/props_sphere_cap_door.rs
          3 crates/topo/tests/a_bending_carrier_on_a_spline_wall_takes_the_general_lane.rs
          3 crates/topo/src/test_support_fixtures.rs
          3 crates/topo/src/replace_face.rs
          3 crates/topo/src/r1_probes.rs
          3 crates/topo/src/props/quad_lane.rs
          3 crates/topo/src/boolean/curved_lane_spline_rows.rs
          3 crates/profile/tests/scalar_lift_door.rs
          3 crates/profile/tests/one_segment_loop.rs
          3 crates/profile/tests/common/mod.rs
          3 crates/profile/tests/bool9r1_probes.rs
          3 crates/geom/tests/surfaces/m5_pr7_surface_projection.rs
          3 crates/geom/tests/r2_turn_probes.rs
          3 crates/geom/tests/curves/speed_upper_bound.rs
          3 crates/geom/tests/curves/ders1_from.rs
          3 crates/geom/src/cover/chart_rows.rs
          3 crates/geom-brep/tests/off_coaxial_drift_oracle.rs
          3 crates/geom-brep/tests/computed_values_enter_as_unknowns.rs
          3 crates/geom-brep/tests/analytic_rung3_certificate.rs
          3 crates/geom-brep/src/ssi/four.rs
          3 crates/geom-brep/src/pcurve_cache/stated_image_rows.rs
          3 crates/geom-brep/src/pcurve_cache/spline_door_rows.rs
          3 crates/geom-brep/src/pcurve_cache/ruling_reading_rows.rs
          3 crates/geom-brep/src/pcurve_cache/rate_rows.rs
          3 crates/geom-brep/src/curve_pair/span_rows.rs
          3 crates/editor-core/src/drive.rs
          2 crates/topo/tests/lane0_r2_probes.rs
          2 crates/topo/src/sphere_region_spline_rows.rs
          2 crates/topo/src/ring_path/spline_wall_rows.rs
          2 crates/topo/src/pcurves/net_period_rows.rs
          2 crates/topo/src/pcurves/derive_without_a_door.rs
          2 crates/topo/src/offset_axial.rs
          2 crates/topo/src/loop_winding/spline_rows.rs
          2 crates/topo/src/link/round_rows.rs
          2 crates/topo/src/census/depth_gap_fuzz.rs
          2 crates/topo/src/boolean/vtxfac_spline_rows.rs
          2 crates/topo/src/boolean/carrier_touch_rows.rs
          2 crates/sweep/tests/m5_pr12_fix_pass.rs
          2 crates/sweep/tests/contact_edge_must_carry.rs
          2 crates/sweep/tests/a_swaying_loft_corner_meters.rs
          2 crates/sweep/tests/a_loft_computes_its_walls_in_t.rs
          2 crates/profile/tests/review_fillet_stored_tangency_r1_probes.rs
          2 crates/profile/tests/r2_bool9_review_probes.rs
          2 crates/profile/tests/guided_replay.rs
          2 crates/profile/tests/bool9_probes.rs
          2 crates/profile/src/lib.rs
          2 crates/geom/tests/surfaces/stretch_sup.rs
          2 crates/geom/tests/surfaces/nurbs_surface_interval.rs
          2 crates/geom/tests/span_bit_identity_ext.rs
          2 crates/geom/tests/review_turn_follow_ups_probes.rs
          2 crates/geom/tests/net_finiteness.rs
          2 crates/geom/tests/curves/review_m5_pr3_attack_interval.rs
          2 crates/geom/tests/curves/projection.rs
          2 crates/geom/tests/curves/piece_coverage_meter.rs
          2 crates/geom/tests/curves/m5_pr7_speed_meter.rs
          2 crates/geom/tests/curves/derivative_at_is_ders1s.rs
          2 crates/geom/src/surfaces/ring.rs
          2 crates/geom/src/surfaces/nurbs.rs
          2 crates/geom/src/curves/nurbs.rs
          2 crates/geom-brep/tests/section_bounds.rs
          2 crates/geom-brep/tests/revolved_point_anchor.rs
          2 crates/geom-brep/tests/pcurve_villarceau.rs
          2 crates/geom-brep/tests/pcurve_spiric.rs
          2 crates/geom-brep/tests/pcurve_frame_premise_rows.rs
          2 crates/geom-brep/tests/pair_section.rs
          2 crates/geom-brep/tests/iso_parse_incidence.rs
          2 crates/geom-brep/tests/interior_iso_review.rs
          2 crates/geom-brep/tests/interior_iso_column.rs
          2 crates/geom-brep/tests/flat_cone_harmonic_images.rs
          2 crates/geom-brep/tests/far_walls_of_many_arcs.rs
          2 crates/geom-brep/tests/conic_sizes_are_decided.rs
          2 crates/geom-brep/tests/cert10r2_probes.rs
          2 crates/geom-brep/tests/a_blend_section_is_a_shared_row_of_its_bands.rs
          2 crates/geom-brep/src/ssi/enclose.rs
          2 crates/geom-brep/src/ssi/certify.rs
          2 crates/geom-brep/src/props/quad/rotational/swap_rows/framed.rs
          2 crates/geom-brep/src/props/quad/rotational/swap_rows.rs
          2 crates/geom-brep/src/dihedral_side.rs
          2 crates/geom-brep/src/curve_pair/touch_spread_rows.rs
          2 crates/geom-brep/src/curve_pair/pose/window/oracle.rs
          2 crates/geom-brep/src/curve_pair/ladder_rows.rs
          2 crates/geom-brep/src/curve_face/spline_face/rows.rs
          2 crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs
          2 crates/geom-brep/src/curve_face/line_patch.rs
          2 crates/geom-brep/src/curve_face/composite/fuzz_rows.rs
          2 crates/geom-brep/src/curve_face/circle_torus/shallow_sweep.rs
          2 crates/geom-brep/src/curve_face/circle_torus.rs
          1 demos/tour/tests/wall_jets.rs
          1 crates/topo/tests/projected_row_chart_box.rs
          1 crates/topo/tests/fixture/mod.rs
          1 crates/topo/tests/fixture/m7_8.rs
          1 crates/topo/tests/an_off_iso_straight_edge_takes_its_general_row.rs
          1 crates/topo/tests/a_circle_no_row_holds_ends_alike_in_every_form.rs
          1 crates/topo/src/wedge_reach/rim_fuzz.rs
          1 crates/topo/src/validate.rs
          1 crates/topo/src/tier3_tests.rs
          1 crates/topo/src/splitting/spline_arc/fuzz.rs
          1 crates/topo/src/splitting/spline_arc.rs
          1 crates/topo/src/solid_contain.rs
          1 crates/topo/src/policy_lane.rs
          1 crates/topo/src/pcurves/joint_point_rows.rs
          1 crates/topo/src/loop_winding/spiric_rows.rs
          1 crates/topo/src/link/apex_rows.rs
          1 crates/topo/src/fixtures.rs
          1 crates/topo/src/face_normal.rs
          1 crates/topo/src/copy_out.rs
          1 crates/topo/src/boxes.rs
          1 crates/topo/src/boolean/reduce.rs
          1 crates/sweep/tests/verbs_offc_consumer.rs
          1 crates/sweep/tests/revolve_determinism.rs
          1 crates/sweep/tests/review_m5_pr10_interval.rs
          1 crates/sweep/tests/r1_p2_probes.rs
          1 crates/sweep/tests/must_carry_rule.rs
          1 crates/sweep/tests/m5_pr10_skin_interval.rs
          1 crates/sweep/tests/general_circle_octant_dual.rs
          1 crates/sweep/tests/extrude_acceptance.rs
          1 crates/sweep/tests/curved_trims_build_at_their_volumes.rs
          1 crates/sweep/tests/clearance_reads_an_iso_bounded_wall.rs
          1 crates/sweep/tests/cell_region_bodies.rs
          1 crates/sweep/tests/blend_ball_side_bits.rs
          1 crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs
          1 crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs
          1 crates/sweep/tests/a_tangent_joint_on_near_concentric_carriers.rs
          1 crates/sweep/tests/a_revolved_wall_arc_join_reads_its_reach.rs
          1 crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs
          1 crates/sweep/src/test_support.rs
          1 crates/sweep/src/blend/surgery.rs
          1 crates/step-import/tests/cert_n2r2_consumer_probes.rs
          1 crates/profile/tests/scalar_channels.rs
          1 crates/profile/tests/open_path.rs
          1 crates/profile/tests/interval_lane.rs
          1 crates/geom/tests/surfaces/stretch_floor.rs
          1 crates/geom/tests/surfaces/review_m5_pr3_attack_interval.rs
          1 crates/geom/tests/reversal_contract/mod.rs
          1 crates/geom/tests/net_finiteness_interval.rs
          1 crates/geom/tests/curves/review_m5_pr3_attack.rs
          1 crates/geom/tests/curves/quotient_bound.rs
          1 crates/geom/tests/curves/param_near_interval.rs
          1 crates/geom/tests/curves/n1r2_dump.rs
          1 crates/geom/tests/curves/ders1_r2_probes.rs
          1 crates/geom/tests/curves/curve3_r1_probes.rs
          1 crates/geom/src/surfaces/sheet.rs
          1 crates/geom/src/surfaces/radius.rs
          1 crates/geom/src/surfaces/half_angle.rs
          1 crates/geom/src/frame.rs
          1 crates/geom/src/curves/periodic_nurbs.rs
          1 crates/geom/src/cover/tests/held_arc_rows.rs
          1 crates/geom-brep/tests/stored_span_winding_bound.rs
          1 crates/geom-brep/tests/shared/point.rs
          1 crates/geom-brep/tests/review_m5_pr3_e2e.rs
          1 crates/geom-brep/tests/review_flux_probes_r1.rs
          1 crates/geom-brep/tests/props_cone_incidence.rs
          1 crates/geom-brep/tests/pn_apex_tangent_generator.rs
          1 crates/geom-brep/tests/pcurve_p1a_meter.rs
          1 crates/geom-brep/tests/pcurve_conic.rs
          1 crates/geom-brep/tests/foot_and_phase_rows.rs
          1 crates/geom-brep/tests/cone_pair_section.rs
          1 crates/geom-brep/src/ssi/one_arc.rs
          1 crates/geom-brep/src/props/quad/rotational/swap_rows/torus.rs
          1 crates/geom-brep/src/props/quad/rotational/swap_rows/sphere.rs
          1 crates/geom-brep/src/props/loop_area.rs
          1 crates/geom-brep/src/pcurve_cache/projected/one_reading_rows.rs
          1 crates/geom-brep/src/pcurve_cache/projected.rs
          1 crates/geom-brep/src/patch_bound.rs
          1 crates/geom-brep/src/pair_section/winds.rs
          1 crates/geom-brep/src/pair_section/spline_implicit/cells.rs
          1 crates/geom-brep/src/nurbs_iso.rs
          1 crates/geom-brep/src/locus_certificate.rs
          1 crates/geom-brep/src/extent/locus_fuzz.rs
          1 crates/geom-brep/src/curve_pair/on_surface.rs
          1 crates/geom-brep/src/curve_face/spline_face/review_r2_rows.rs
          1 crates/geom-brep/src/curve_face/composite/rows.rs
          1 crates/editor-core/tests/m10_p_fence.rs

## What the sweep cannot see
- A crossing behind a named wrapper: counted once at the wrapper (clearance `carrier_lifted`,
  `certified_lift`, quad_lane `lift_carrier`, SectionLoop::channel, test helpers named `lifted`);
  its callers are not counted.
- Leaf maps `Point3/Vec3/Mat3/Affine3::map` (and `try_map`): closure-taking, also used for
  same-scalar arithmetic; not in the pattern. `Ellipse::mapped`/`Circle::placed` (a frame map at
  one scalar) is not a crossing.
- A trait object: `&dyn Lift` only appears inside `crossed_to`; checked, no other.
- A generic `T::map_scalar`: none (no trait declares map_scalar; checked `trait .*map_scalar`).
