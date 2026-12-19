---
id: main-red-nine-nightly-rows-no-row-holds-at-819bd42a26
kind: issue
title: Main red (nightly 12-19, 819bd42a26): nine rows red that no open row holds, unattributed past the 200-commit cap
status: open
opened: 2026-12-19
priority: P1
cost: M
---


Found by the GREEN orchestrator reading nightly run 50448586029 (main 819bd42a26, 2026-12-19), the first night since 12-16 whose eps legs ran. `nightly-attribution` named no merges: 221 commits since 065417abc3, past its 200-commit cap. No open row named these:

- **Step-import, TAIL_TURBINE.stp** (every eps): `step-import::all tier_gate::every_corpus_import_passes_the_shared_gate` (`crates/step-import/tests/tier_gate.rs:1283`) and `wild::wild_refusals_are_typed_and_name_their_class` (`crates/step-import/tests/wild.rs:601`). Want "edge #217: a built spline carrier whose end reads at or before its start"; main reads "entity #170: a built spline carrier whose end does not project onto it".
- **Revolve latitude** (every eps): `sweep::all a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration` (`a_sweep_keeps_the_frame_it_is_handed.rs:1026`): "the full washer" reads `(true, 291, 394)` against its pin.
- **Coaxial seam** (1e-12): `a_reflex_corner_on_a_cells_side::the_coaxial_seam_at_interval` and `::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex` (`a_reflex_corner_on_a_cells_side.rs:332`): "refuses uncertified across an edge, by the departure: Embedded".
- **Lens cell** (1e-12): `a_lens_cell_wide_past_its_ball::a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval` (`:118`): B ∖ A refuses `CrossingInsertion … DescriptionUncertified … Incidence … Undecided`.
- **Two caps at a node** (1e-12): `rim_star_nodes::two_caps_on_one_plane_at_a_node_refuse_by_name` (`rim_star_nodes.rs:1089`): escalates `Crossing(OnEdge)` at margin 1.0002e-12 where the row wants a named refusal.
- **Shallow dome** (1e-6): `a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64` (`:196`): refuses `BandGap { predicate: "self_intersection_gap", … }`.
- **Fin crown** (1e-12 and default): `topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded`.

The 1e-6 leg's four `self_intersection_proves_injectivity` rows that the attribution lists are the leg's budget stop, not reds.

Done when each is bisected to its merge and re-blessed with the reason, or pinned at main's reading with the fix row filed on the owner.
