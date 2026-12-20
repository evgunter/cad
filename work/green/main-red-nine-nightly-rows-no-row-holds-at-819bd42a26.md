---
id: main-red-nine-nightly-rows-no-row-holds-at-819bd42a26
kind: issue
title: Main red (nightly 12-19, 819bd42a26): nine rows red that no open row holds, unattributed past the 200-commit cap
status: closed
opened: 2026-12-19
priority: P1
cost: M
closed: 2026-12-19
---


Found by the GREEN orchestrator reading nightly run 50448586029 (main 819bd42a26, 2026-12-19), the first night since 12-16 whose eps legs ran. `nightly-attribution` named no merges: 221 commits since 065417abc3, past its 200-commit cap. No open row named these:

- ~~**Step-import, TAIL_TURBINE.stp** (every eps): `step-import::all tier_gate::every_corpus_import_passes_the_shared_gate` (`crates/step-import/tests/tier_gate.rs:1283`) and `wild::wild_refusals_are_typed_and_name_their_class` (`crates/step-import/tests/wild.rs:601`). Want "edge #217: a built spline carrier whose end reads at or before its start"; main reads "entity #170: a built spline carrier whose end does not project onto it".~~ Pinned red at main's reading (lane A, PR 9611): bisected to ONEROUND's PR 9446; fix row `work/oneround/tail-turbines-edge-170-refuses-at-its-end-foot-since-the-foot-reads-its-distance.md` (P2).
- ~~**Revolve latitude** (every eps): `sweep::all a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration` (`a_sweep_keeps_the_frame_it_is_handed.rs:1026`): "the full washer" reads `(true, 291, 394)` against its pin.~~ Re-blessed at 291 / 394 (lane A, PR 9611): bisected to ONEROUND's PR 9413, whose full revolve mints copies on their originals' points and joins through `fuse`; the partial washer is unchanged.
- ~~**Grazing hole** (1e-6, not in the first list: `tier_gate` stopped on it before TAIL_TURBINE): `tests/fixtures/wrap-tip-review/hole_grazing_the_pole.step` wants "Escalated { check: MapResidual"; main reads "a face's boundary could not be mapped onto its surface: the boundary is undecided".~~ Re-blessed at that prose (lane A, PR 9611): bisected to CIW's PR 9528, which took the `Debug` dump out of step-import's verdicts.
- ~~**Coaxial seam** (1e-12): `a_reflex_corner_on_a_cells_side::the_coaxial_seam_at_interval` and `::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex` (`a_reflex_corner_on_a_cells_side.rs:332`): "refuses uncertified across an edge, by the departure: Embedded".~~
- ~~**Lens cell** (1e-12): `a_lens_cell_wide_past_its_ball::a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval` (`:118`): B ∖ A refuses `CrossingInsertion … DescriptionUncertified … Incidence … Undecided`.~~ Pinned red at main's refusal at 1e-12 (lane C, PR 9612): born red, the same refusal on PR 9552's own head (EMBEDCHART), whose gate never ran the slow row at 1e-12; fix row `work/embedchart/the-lens-witness-does-not-build-at-interval-at-1e-12.md` (P2).
- ~~**Two caps at a node** (1e-12): `rim_star_nodes::two_caps_on_one_plane_at_a_node_refuse_by_name` (`rim_star_nodes.rs:1089`): escalates `Crossing(OnEdge)` at margin 1.0002e-12 where the row wants a named refusal.~~
- ~~**Shallow dome** (1e-6): `a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64` (`:196`): refuses `BandGap { predicate: "self_intersection_gap", … }`.~~
- ~~**Fin crown** (1e-12 and default): `topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded`.~~ Held by EMBEDCHART's open `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`, its priority left to EMBEDCHART (lane C, PR 9612; the GREEN orchestrator's ruling, 2026-12-19: not trimmed, ignored or reseeded, as GREEN's charter forbids those on a gating row). A timeout, not a wrong answer: bisected by probe to PR 9557's merge `21edc16c10` (over 20 minutes there, 18 s at PR 9523's merge `344945d175`); on main it passes in 3367 s, past the nightly's 1800 s end, its verdicts unchanged. The timing evidence is on that row.

The 1e-6 leg's four `self_intersection_proves_injectivity` rows that the attribution lists are the leg's budget stop, not reds.

Done when each is bisected to its merge and re-blessed with the reason, or pinned at main's reading with the fix row filed on the owner.
- 2026-12-19 (GREEN, lane B, PR 9615): took off the coaxial seam, two caps at a node and the shallow dome, each bisected locally over main's first-parent merges (sweep's `all` at opt-level 1). Coaxial seam: PR 9507 (plane × torus on the section value) embeds `B − A` as built and off the dyadics at 1e-12; re-blessed. Two caps at a node: PR 9336 (C5's end rule) escalates `Crossing(OnEdge)` on the end chord in band at 1e-12 with the seams off the nodes; re-blessed. Shallow dome: PR 9445 (the share-nothing bracket) refuses the hollow `BandGap` on a stalled bracket at 1e-6; pinned red on `work/embedwalk/a-shallow-domes-hollow-refuses-bandgap-on-a-stalled-bracket-at-1e-6-since-the-share-nothing-bracket.md`.
- 2026-12-19: closed. Every row is struck: lanes A, B and C have bisected each to its merge and re-blessed it or pinned it on its owner's row.
