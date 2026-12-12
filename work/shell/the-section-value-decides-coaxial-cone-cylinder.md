---
id: the-section-value-decides-coaxial-cone-cylinder
kind: issue
title: The section value decides the coaxial cone × cylinder pose and lists its circles
status: closed
opened: 2026-12-06
priority: P1
cost: M
refs: [the-elsewhere-pairs-are-spelled-three-times, route-pose-reads-oblique-cone-cylinder-on-its-closed-form, the-cone-poses-read-elsewhere-have-no-germ-frame]
closed: 2026-12-07
pr: 8639
---


Filed by SHELL's one-dispatch unit (`the-elsewhere-pairs-are-spelled-three-times`, PR 8611), on the SHELL orchestrator's ruling of its cone × cylinder fork (option C).

Cone × cylinder is the one pair whose readers still choose a method by kind. `geom_brep::pair_section` builds every pose of it (`cones.rs` `ConeRuledPose::against_wall`, the ruling sweep). `geom_brep::intersect::route_pose`'s `(Cone, Cylinder)` arms and `topo` `offset_derive::closed_candidates`'s `coaxial_cylinder` bypass skip the value and read `cone_cylinder_section`, the coaxial closed form, which refuses every other pose `RoutesToGeneralRung`.

## Evidence (measured on PR 8611's branch, instrumented ci-profile runs)

1. **The built section and the closed form agree on the coaxial pose, but the value has no closed carrier.** The value lists two `Loop` components whose carriers are `ClassCarrier::General`. Their witnesses lie 1e-16 off `cone_cylinder_section`'s circles, and the marched carriers lie within 1.25e-12 of them (band 1e-9). At an in-band tilt (`0.5·zero/region`), the closed form escalates `coc_coaxial` in 3 of 5 poses where the value still builds two general loops.
2. **Reading the value as it stands breaks the import and the offset.** On 90 import-path calls the closed form gives circles where the value escalates `ruling_cut`: the edge is the circle, and it lies on its own region's boundary. The calls come from step-import's `wild::wild_files_import_and_agree_with_the_oracle`, `two_records_of_one_round_surface_become_one` (five rows), `probe_vol`, `probe_sense`, `onb_wild_normal_census` and `a_relation_the_file_band_reads_zero_is_snapped`. Where the value does build, `offset_derive::listed` gets `General` carriers, so the offset lane refuses `Value(GeneralRung)` on every countersink edge.
3. **Answering `Elsewhere` for the coaxial pose breaks the booleans.** The section table would hold no entry, so the join's frame (`join.rs` `conic_section_frame_at`) answers `NoArm`, as `the-cone-poses-read-elsewhere-have-no-germ-frame` names for cone × sphere and cone × torus. These rows read a coaxial cone × cylinder on the value today:
   - `a_rod_unions_with_what_ends_on_its_rim::a_rod_unions_with_a_frustum_on_its_cap`
   - `a_closed_rider_lying_in_a_face_refuses_its_slit_form::a_closed_rim_in_a_bore_refuses_its_slit_form`
   - `a_curved_keel_on_the_floor_refuses_its_slit_form`
   - `pi_seam_and_kiss_through_the_boolean::a_cap_abutting_on_the_rim_glues_a_seam_or_a_continuation_undeclared`
   - `cone_operand_rows::a_tangent_plane_refuses_and_a_sector_on_the_cone_face_builds_where_it_certifies`
   - `germ_cone_section_rows::the_coaxial_pin_clears_by_w2`
   - `germ_cone_section_rows::the_preview_pairs_clear_with_the_sweeps_events`
   - `topo` `section_cert_cone_rows::coaxial_partners_meet_the_cone_in_parallels`
4. **The gate's rows.** Reading `route_pose` on the value serves an oblique or offset-parallel cylinder. That moves `replace_face::pose_reach_rows::a_cone_cylinder_pose_is_read_at_the_apex`. The coaxial pose is then also read at the value's region lever rather than at the edge's distance from the apex, which moves `a_cone_cylinder_tilt_is_levered_at_the_edges_distance_from_the_apex`. At `k = 1.3` it escalates `coc_axes_parallel` today; the value builds there.

## Shape

The value decides the coaxial pose in `ConeRuledPose`'s wall arm, ahead of its ruling sweep, on `cone_cylinder_section`'s own trileans (`coc_axes_parallel`, `coc_coaxial`) read at the value's region. Exactly coaxial, it lists the two circles as `ClassCarrier::Closed` components, with their witnesses and windings, as cylinder × sphere lists its coaxial circles. In band, it escalates. Generic, it sweeps as now. No pose of the pair is `Elsewhere`.

Then:
- `route_pose` reads cone × cylinder on the value like the other cone pairs.
- `closed_candidates` drops `coaxial_cylinder` and takes the circles through `listed`.
- The import reads them through the offset lane, as before.
- The join keeps its table entry, a closed carrier where it carries a marched one today.

C5 already decides "exactly degenerate → the closed form, in-band → `SectionError::Escalated`". This changes the value's code, not what C5 decides. `route(Cone, Cylinder)`'s note is re-worded to say the value builds the coaxial circles.

This settles SECTCONE's `route-pose-reads-oblique-cone-cylinder-on-its-closed-form` in the "value, every pose" direction. The boolean rows in Evidence 3 must stay green or be re-pinned with a reason. The two pose rows in Evidence 4 are re-pinned to the value's lever and predicate, and the PR says what moved.

## Closed (2026-12-07, PR 8639)

ConeRuledPose's wall arm asks `cone_cylinder_section` ahead of its other rows. A coaxial wall lists its admitted circles as `Loop` components carried `ClassCarrier::Closed`, and an in-band wall escalates (`coc_axes_parallel`/`coc_coaxial`). Both bypasses (route_pose's and offset_derive's) are gone. C5 is unchanged; only the (Cone, Cylinder) route note is re-worded.

The rows that pin it:
- `a_wall_on_the_cones_axis_is_two_closed_circles_either_way_round`
- `a_wall_in_band_of_the_cones_axis_escalates`
- `a_coaxial_walls_circles_are_admitted_by_their_station_not_the_region`
- the countersink booleans for each nappe: `a_pin_through_a_countersink_reads_both_nappes` and `a_pin_through_a_downward_countersink_reads_the_other_nappe`

Left open and filed:
- The circles are admitted by station reach, not by the region, because the offset lane asks over the OLD edge's ball: SHELL P1 `the-offset-lane-asks-the-section-value-over-the-old-edges-ball`.
- The coaxial pose records no coincidence: SECTCONE P2 `the-coaxial-cone-cylinder-pose-records-no-coincidence`.
