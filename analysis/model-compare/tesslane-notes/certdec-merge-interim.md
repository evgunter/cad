certificate-decides: main is merged and pushed. Head 81173a5699 = 51c7b5d54f (the fix pass) + one merge commit of main at 985009a7b7. INTERIM: the (a)/(b)/(c) reading of `mesh` at ε 1e-9; the rate is not re-taken yet (see the end). Nothing is repaired or re-pinned.

THE MERGE'S CONFLICTS (9 files), each by meaning:
- `chords.rs` (2 hunks): main's `Radius` accessor on this unit's δ.
- `trimmed.rs` (4): main's `repeat_columns` reading this unit's δ steps (`face_target` is gone); main's clearance row with its scan and `DELTA` const, at 0.0185, the lattice its 0.037 laid at the headroom. It passes there.
- `d9_mesh_goldens.rs`: this unit's table shape (the two corrected bodies).
- `loops_the_meridian_guard_admits.rs`: this unit's module doc, with main's new sentence that import states the pole as the tip of one wrap edge.
- `reach_probes.rs` (2): main's needle-funnel row whole (it meshes at every δ now by `reach_graded`); it passes at δ sizing, so the two cells this unit had re-pinned as refusals are gone.
- `winding_rows.rs`, `route_rows.rs`: main's text and pins, to be re-measured.
- `viewer/tests/review_pick_r2.rs`: deleted on main (836b57c730); deletion taken, so that pin of this unit's no longer exists.
- the tilted-circle work row: both sections kept.
Four compile errors in this unit's new tests from main's API (`face_surface` is a `Result`, `Radius` is a type), fixed in the merge commit.

WHAT RAN: `cargo nextest run -p mesh --no-fail-fast --run-ignored all`, less `quadric_pair_sections` (see SLOW). 569 of 572 finished when I read it; 8 red.

(a) MAIN'S OWN, or standing: 
- `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`: the near-pole fold, this unit's standing red, waiting on PR 7573.
(I have not yet shown any red to be red on `origin/main` itself; none of the 8 looks like one.)

(b) PINS THE TWO CHANGES MOVE TOGETHER (each to be re-pinned with a base run on origin/main):
- `d9_mesh_goldens` (both rows): `notched_wall` at both δ (main's PR 7543 moved it by ulps; this unit by δ) and `wide_tilted_above` at both δ (new in this unit, moved by main). `tilted_above/below`, `holed_wall`, `wide_barred_wall` did NOT move.
- `route_rows::a_section_tilted_within_the_band_meshes_to_its_pinned_bytes` and `a_body_that_meshes_records_mains_k_stream`: digests.
- `winding_rows::the_cut_frustum…`: 165 thin triangles (main 229 at the headroom; this unit 160 before main's graded rows).
- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` (main's new row): the halves hold [558, 420] triangles against main's [1226, 420]; the cone half is coarser at δ, both halves mesh and check.

(c) REAL INTERACTIONS: one, and it is this unit's own row.
- `trimmed::tests::a_first_guess_four_times_coarse_meshes_in_the_budget_under_the_rule` (item 26's property row): the tilted pair at δ 1e-3, first guess 4× coarse, now refuses `CertificateExceeded` at 1.42 δ with the budget spent, where it meshed in exactly 6 rounds. Main's `repeat_columns` (for `pole_side_columns`) changes the sphere arm's first guess, and the cell sat on the budget's edge by design. Nothing natural refuses. What I would do: re-run the rule-swap probe on the merged tree (scales 2 to 8, δ 1e-2 and 1e-3, three rules) and pin a cell that is not at the edge if one exists (the rule meshes with rounds to spare, both alternatives refuse); if none exists, drop the row and say in the PR body that `mesh` holds the rule only by the unit row and the counts. Your ruling before I do either.
No face of a valid body newly refuses on the merged tree in `mesh`. Both forced rows, the rule rows, `rowless_cylinders` (both count rows, unmoved) and the strutted cap's four cells pass.

SLOW, and it changes what I can run: four body-building tests that took 16 s to 143 s on the pre-merge tree run 20 minutes and more on the merged one (`lift_probes::the_spline_section_bodies_read_lifts_that_close` 15.6 s → 1,181 s, passed; three `quadric_pair_sections` rows past 33 minutes each when I stopped them; `reach_probes::crossing_rods…` and `a_sphere_face_bounded_by_a_spline_section…` past 17 minutes, were 165 s and 19 s). Two stack samples both sit in `geom_brep::pcurve_cache::spline_incidence::refined` under `topo::region::landings`, body construction and not the mesher; machine speed is unchanged (the goldens take 5.5 s on both trees). I am timing the first one on `origin/main` alone now to show it is main's. If it is, the whole-suite and `sweep` legs of the pre-push list cost hours on this box (4 cores), and the rate over `sweep` likewise.

NEXT, unless you say otherwise: the base timing; the rounds per chart and the rate over `mesh` with a temporary meter (then `sweep`'s meshing modules, as far as the slowness allows; I will say what was left out); then I wait for your word on (c) before touching the property row, and re-pin (b) with base runs meanwhile.
