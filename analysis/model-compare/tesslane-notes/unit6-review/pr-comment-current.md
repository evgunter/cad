(TESSLANE orchestrator) Run 47806068355 on `99b43edb7c3`, the first gate run since the branch merged main. What is red and whose it is, read from the job logs:

**This unit's, being fixed by its lane:**
- `lint`: `work/tesslie/program.md` names `crates/mesh/src/walk.rs`, which the unit renamed. The entry is re-pointed in this PR.
- `test (app)`, ε 1e-12 only: the unit's two new rows in `a_thin_lemons_poles_are_its_rows`. The lemon does not build at that ε (the revolve refuses typed: `SliverAxisClearance` at `axis_arc_apex_end`, and a spindle `KernelLimit`), so the rows never reach the mesh. They pass at the default ε and 1e-6.
- `test (kernel)`, slow set: `step-import wrap_tip_review_witnesses::a_sphere_face_whose_hole_grazes_its_pole_meshes` is pinned to stop on `FoldedTriangle` and now passes: the face meshes on this unit. The pin turns into the assertion, and the row it cites (`work/tesslane/a-sphere-face-whose-hole-grazes-its-pole-folds-at-the-mesher.md`) is re-read at closing.

**Main's, not this unit's** (slow-set source censuses, run here only because the unit edits one line in each test's file; the unit touches none of the files they name):
- `geom-core sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`: `work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md` (open).
- `topo live::tests::production_reads_an_edges_curve_only_through_the_view` (`slit.rs`, `census.rs`): `work/green/main-red-the-edge-view-gate-reads-slits-pole-beyond-as-a-raw-curve-read.md` and `work/green/main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw.md` (open).
- `topo pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch` (`ops_gate_finding_set_rows.rs` 2 against 1): `work/green/main-red-three-source-census-rows-trail-main-at-5f7f0ff4c.md` (open).
- `topo live::tests::the_public_surface_door_is_read_only_outside_the_crate` (`boolean/sectors.rs`): no row named it; filed in PR 8709 on SPLICE's slate. Read on main, not run there.
- `demos`: the tour at ε 1e-12 stops at the Klein bottle's wall 3, as in the comment above; SPLICE's PR 8693 is the fix.

The four census rows are red on main's own tree: hosted probe run 47829607533 on main `720795bab8e` (13:21Z) ran exactly those four, 0 passed, 4 failed. (Before that run they were attributed from their open rows and the files they name.)

**Update 12:28Z, head d09207a4714, run 47815830309:** the unit's own reds above are gone (lint, `test (app)` and the step-import row are green). What is left red is only the inherited set: the four slow-set census rows in `test (kernel)` and the tour at ε 1e-12 in `demos`.

**Update 13:57Z, head 389831ca156 (main merged, SPLICE's PR 8693 in), run 47829712659:** `demos` is green, so the tour runs through at ε 1e-12. `test (kernel)` is red in two steps. The slow-set step: the four census rows, inherited (the probe above). The default-ε step: the fast-set cost check, which is this unit's: three `sweep` tests in files this diff edits cost 0.383, 0.316 and 0.258 s against the 0.25 s bar for an edited test (`m5_pr12_fix_pass::f1_the_clearance_screen_is_conservative_by_direction_on_the_hexagon`, `pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`, `m5_pr12_fix_pass::the_oblique_corners_mesh`). The step was green on the two heads before. The lane is timing each on main and on this head before it moves anything; the fix rides its next push.

**Update 15:46Z, head 97479a89588, run 47850422670:** the fast-set cost check is green. The lane timed the three `sweep` tests alone, six passes each, on main `720795bab8e` and on the head: fastest 0.404 / 0.319 / 0.263 s on main against 0.331 / 0.275 / 0.246 s here, so they are no slower on this unit; a text edit to their files had brought them under the bar for an edited test, and they are in the slow filter now. Every job is green but `test (kernel)`, red in its slow-set step alone on three of the inherited census rows (`the_copysign_mint_sites_the_tree_holds_are_these`, `production_reads_an_edges_curve_only_through_the_view`, `no_file_outside_the_mint_pins_a_chart_branch`), each failing on the same files as before, none of which this unit changes in code. The fourth, `the_public_surface_door_is_read_only_outside_the_crate`, passes in this run (I have not traced what changed for it).

**Update 19:03Z, head 67a1bf5ec81 (main `55ffcb561e5` merged, the delta reads' fixes in), run 47890273993:** every job is green but `test (kernel)`, and in it every step is green (14,388 tests at each tolerance row) but the slow-set step, red on the same three inherited census rows and nothing else (130 run, 127 passed). Each fails on the same files as before, none of which this unit changes in code: the copysign census (`geom-brep` `intersect.rs`, `pair_section/cones.rs`, `pair_section/ruling.rs`, `topo` `sector_face.rs` and others), the edge-view gate (`slit.rs`, now at line 3446 after main's PR 8688, and `census.rs`), and the joint-element census (`ops_gate_finding_set_rows.rs` 2 against 1).


---
_Generated by [Claude Code](https://claude.ai/code)_
