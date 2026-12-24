---
id: main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c
kind: issue
title: Two geom-brep slow rows are red at 1e-6: the loop order near a node, and the arc dipping past the rim
status: open
opened: 2026-12-03
priority: P2
cost: M
---


Found by GERM's `[sizes]` S5 lane (`germ/sizes-s5`, PR 8072) running
its diff's slow selection at `CAD_TOLERANCE_EPS=1e-6`. Each row below
was replayed on a clean worktree of `origin/main` at `c9cc651d9c`
(`cargo nextest run --profile ci --ignore-default-filter`, the same
filter) and is red there with the same panic; none has an open row
that names it.

## Measured

A fuzz fixture's witness that the 1e-6 band cannot decide (S3a's
`Radius::fixture`, S3b's `RingTorus::fixture`): the fuzzer draws a
radius, or a ring's `R − r`, within the band of zero, and the fixture
door panics where it should redraw or skip:
- `geom-brep` `curve_face::conic_quadric::ellipse_rows::graze_rows::no_certified_miss_on_a_graze`:
  `crates/geom/src/surfaces/radius.rs:255`, margin `5.7e-6` in `(1e-6, 1e-5)`.
- `topo` `boolean::section_cert::section_cert_rows::every_torus_touch_holds_against_a_sampling_oracle`:
  `radius.rs:255`, margin `9.3e-6`.
- `geom-brep` `pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual`:
  `crates/geom/src/surfaces/ring.rs:292`, margin `8.6e-6`.
- `geom-brep` `pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual`:
  `ring.rs:292`, margin `1.5e-6`.

Four more, each its own reading at the coarse band:
- `topo` `boolean::section_cert::section_cert_rows::a_far_origin_does_not_move_a_pins_offset`
  (`section_cert_rows.rs:1738`): "the touch is read off the pivot",
  `ct_critical_gap` at `z = −9.5e-11`.
- `geom-brep::all` `pair_section::one_loop_keeps_its_order_near_the_node`
  (`tests/pair_section.rs:942`): `d 0.2, R 0.699` refused
  `TubeStraddles` with a zero verdict over 437 boxes.
- `geom-brep::all` `pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`
  (`tests/pair_section.rs:1305`): 418 transverse poses counted of 594.
- `geom-brep` `pair_section::spline_implicit::rest_rows::an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2`
  (`rest_rows.rs:624`): an arc dipping `30 ε` past the rim escalates at
  its domain hold (`PlaneNurbsHull`, margin `1.3e-6`) instead of
  refusing at limb 2.

One more, red on that main at the default ε too:
- `sweep` `pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
  (`tests/pi_seam_and_kiss_through_the_boolean.rs:892`): "k = 0.9, order
  0: refuses". Its `±0.9` arm is the one
  `work/germ/boolean-in-span-readings-of-grazing-roots-are-levered-by-arc-length.md`
  pins (then escalating on `curve_pair_span_end_chord`); that row named
  the pin, not this red, and is closed as moot.

Also red on that main, each with an open row already: `topo`
`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
(`work/green/main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed.md`)
and `sweep`'s `a_spiric_cut_far_off_and_turned_reads_as_at_home` rows at
the default ε
(`work/green/main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build.md`).


## 2026-12-07 — the `sweep` row settled (HELDRECORDS `pi-seam-main-red`)

`a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
was red at every ε, not only at 1e-6. PR 8039 turned its `±0.9` arm from
the chord escalation to a build. The row now pins that build and is green
at the default ε, 1e-6 and 1e-12
(`work/green/main-red-two-pi-seam-slow-rows-at-the-default-eps.md`).
The other eight rows here are untouched.

2026-12-24 (tracker clean-up): two rows are left, `one_loop_keeps_its_order_near_the_node` and `an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2`; neither was re-run here. The four fuzz draws are carried to `main-red-the-near-locus-patch-fuzz-draws-a-fixture-torus-whose-ring-is-negative`. The far origin and the Morse count are pinned (PR 9523) on ORBIT's rows, and the `sweep` row is green.
