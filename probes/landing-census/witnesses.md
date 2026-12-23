# Solids to ask beside the census tests

For the V-THROUGH group (two plane faces, both read on through a vertex they
share alone), from the merge lane, 2026-12-23. Both use the helpers of
`crates/sweep/tests/rim_star_nodes.rs` (seams off the nodes, `PHI = 0.4`), at
the default eps, f64. Main and the gate refuse each `Uncertified`, Departure,
plane against plane at the node vertex (1, 0, 0), in 1 to 2 s.

1. foot less half rod: `subtract(fin(foot()), fin(across(&rod(0.0, 4.0))))`.
   The end disc's rim circle and the cap's arc and ruling all run along one
   line at the node, so both faces hold 180 degrees there.
2. mouth with half rod: `union(fin(square_mouth()), fin(across(&rod(0.0, 4.0))))`.
   Its edges at the node were not read, so whether it is this shape is open.

# V-THROUGH on embedgate/pinned-two-face-pair (provisional)

From that lane, 2026-12-23: its local merge of `489c12dc60`, `eb80d42a811` and
the gate `c7b5eb7c34`, default eps, untraced. The reading is still in review.

- **Pass, 11:** a_tilted_plane_through_a_cap_vertex, a_split_through_the_seam,
  a_pinned_sub_arc_joint, a_full_turns_pinned_vertex, a_section_touching_a_rim,
  the_boolean_reads_a_grazing_vertex, the_split_reads_a_grazing_vertex,
  a_split_through_a_strut_vertex, a_boolean_through_a_strut_vertex,
  a_seam_split_at_a_grazing_tilt, along_the_miss.
- **Embed, and pin the old refusal, 2:** a_sliver_whose_wall_closes_a_lens at
  both scalars. To re-pin.
- **Still refuse, 10:** a_boss_over_a_hole_by_pose, a_boss_over_a_hole_tangent
  (faces not printed); a_rim_in_a_face_beside_a_resting_ridge,
  a_grazed_rim_lands_whole, a_section_end_reads_the_same,
  a_section_end_at_the_band_edge (Departure at an edge);
  a_split_through_a_seam_vertex, the_side_readers_reach,
  a_far_stated_planes_section (Departure at a vertex);
  a_kill_across_a_closed_meridian (pair budget).
- **Not run, 2:** ellipse_rims_tangent_outside, planes_through_a_seam_cap.

## Its ten remaining reds, traced (`3ef909f25c`, provisional)

| test | what refuses now |
|---|---|
| a_boss_over_a_hole_by_pose, a_boss_over_a_hole_tangent | the V-THROUGH refusal itself, 92 times; then two circles recorded tangent, 4 (by_pose was cut at 900 s and also logs a cylinder pair's budget) |
| a_split_through_a_seam_vertex, the_side_readers_reach, a_far_stated_planes_section | junction shape C, the cylinder's half |
| a_grazed_rim_lands_whole | junction shape C, cap and wall |
| a_section_end_reads_the_same, a_section_end_at_the_band_edge | a shared ruling against an unshared ellipse at 90 degrees, on a cylinder |
| a_rim_in_a_face_beside_a_resting_ridge | a horn on a cylinder: a shared circle and an unshared ellipse leaving one way |
| a_kill_across_a_closed_meridian | a spindle face with four meridian edges at one vertex, against a plane, on the pair budget |
