---
id: the-point-carrier-fixture-goes-when-the-carriers-door-lifts
kind: issue
title: The f64-body-held-as-points fixture is deleted, and its rows and the pinned refusals go back onto the production loft, when a carrier holds enclosure knots
status: parked
blocked_on: [an-enclosure-carrier-holds-point-weights-and-knots]
opened: 2026-11-22
priority: P2
cost: E
refs: [f64-built-data-is-built-at-t]
---


Filed by the `f64-built-data-is-built-at-t` lane, 2026-11-22. Triggered by `work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md` S5z (the carrier's door admits an enclosure knot).

A loft at an enclosure scalar is built in `T`. Its chord-length parameters are enclosures there, and until a carrier holds one the loft refuses (`CarrierKnotNotAPoint`). Two kinds of row stood on main's lifted `f64` skin and were sorted in PR 7292. Both are interims, and this row is their end.

## 2026-12-26: the weights are in, and what is left waits on the knots

A carrier holds a weight that is an interval (`work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md`), so an arc section lofts at `Interval`. `CarrierWeightNotAPoint` is deleted, and every row it alone kept is back on the production loft: `semicircle_prism` and its users, `lens_walled`, the lune, `a_loft_computes_its_walls_in_t`'s arc legs, the one-segment loop, the cone loft's struts, stacked arcs at v-degree 1.

What is left refuses for an averaged **knot** (`CarrierKnotNotAPoint`), and waits on `work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`'s S5z.

## Delete the fixture, and move its rows onto the production loft

`sweep::test_support::f64_body_held_as_points` and `f64_body_held_as_points_construction` (`crates/sweep/src/loft.rs`, `test_support.rs`) build the `f64` body and enter each carrier value at `T` as a point. When a carrier holds a wide knot, delete them, with `loft_along_held_as_points` (`test_support.rs`), and build these from `loft_body` at their scalar, or `loft_along` where the sections stand along a curve:

- `crates/sweep/tests/self_intersection_proves_injectivity.rs`: `slab_wall_pair` (`a_gap_over_a_metre_is_read_in_metres`, `a_wall_pair_closer_than_the_bound_is_violated_not_separated` and the helper's other rows) and `arc_spine` (`an_arc_spine_past_a_full_turn_reads_violated`, `an_arc_spine_short_of_a_full_turn_holds`, `arc_spine_walls_with_knots_ulps_off_their_splits_hold_against_themselves`).
- the same file's rows through `loft_along_held_as_points`, which stood on the fitted sweep and its stated knots until that went (2027-01-02): `a_370_degree_flat_ribbon_reads_violated`, `a_closed_spine_reads_violated_top_against_bottom`, `the_s_duct_walls_hold_against_themselves`, `a_long_helical_loft_certifies_within_the_default_budget`, `the_half_turn_helixs_caps_hold_against_its_walls_at_both_scalars` and `a_bent_annulus_lofts_walls_hold_against_themselves_at_both_scalars`.
- `crates/sweep/tests/r1_area_gauge_probes.rs` `r1_e2e_gauge_is_silent_at_the_interval_lane`.
- `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` `a_loft_of_arc_sections_at_interval_turns_its_rims_onto_enclosed_units`. It asks about `ValidatedProfile::lift_onto`, whose one caller is the fixture, so it goes with both.

The bodies are wider then (a few ulps per value), so a row that pins a count or a decision at an exact edge is re-read, not restored.

## Turn the pinned refusals back into what they ask

Each of these pins the door's refusal and says in its message what to ask once the loft builds. They go red when the door lifts for knots; that is the signal.

- `bool6_r2_probes::r2_middle_slab_band_edges_at_interval` and `bool6r1_probes_interval::an_interior_slab_at_the_band_edges_decides_the_same_at_interval`: the step the stacking door passes.
- `a_swaying_loft_corner_meters::a_swaying_loft_builds_closed`: the v-degree 2 bodies at `Interval`.
- `an_arc_loft_seams_its_rational_wall_at_every_spacing`: the stacked arcs at v-degree 2 and 3.
- `demos/tour/tests/wall_jets.rs`: the lily blade's walls and the rim-tangent loft's at `Interval`.
- `e6_split_reads_interval`'s `knotted_loft`, which wants a loft that fails in every leaf: it then needs another node that does.

## 2026-12-24, tracker clean-up

Parked: nothing here can start before the carrier's door admits an enclosure knot, which is the row in `blocked_on`.
