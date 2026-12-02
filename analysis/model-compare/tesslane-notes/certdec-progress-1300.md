certificate-decides: PROGRESS, not the report. Head fc5b887f20 (pushed): 3fc78ecd56 + one commit renaming the two-hole row in `.config/nextest.toml`'s slow set and timing list (the rename of fix-list item 7 would have failed the slow-set name check).

The pre-push list is running on that pushed tree. In so far:
- green: fmt (and benches'), `work.py lint`, `run-gates.sh`, the doc gate, clippy on the workspace, on `viewer`, on `mesh --features budget`.
- `mesh` fast rows (slow set in, the four body-building rows out), 569 tests: ε 1e-9 568 pass, ε 1e-6 568 pass, the one red both times the fold cell. ε 1e-12: 565 pass; beside the fold cell, both `d9_mesh_goldens` rows and `the_one_slit_band::a_filleted_holes_one_slit_band…` fail BUILDING their fixture ("the rim fillets: BlendRefusal … KernelLimit { operand: Torus … }", `tests/common/mod.rs:598`), no mesh is reached. I take it for main's at that ε and will show it on `origin/main` at 1e-12 before the report.
- `cargo test -p mesh --features budget` (same four rows skipped): lib 259 of 259, `tests/all.rs` 312 of 313, the fold cell.
- `viewer`, whole suite: 1,291 of 1,291.
- running now, once, at ε 1e-9: the four body-building `mesh` rows, then `sweep`'s 131 meshing modules uncapped. Hours, by main's slowness.

`sweep` reds read so far (from the capped meter run), each run on `origin/main` 985009a7b7 alone:
(a) main's own, red there too: `a_spiric_cut_far_off_and_turned_reads_as_at_home` (six rows), `bisector_nodes::the_near_node_poses_at_the_witness_band`, `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`.
Folds, green on main alone: `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` (standing) and `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds` (new since the merge; my 11:5x message).

After the slow legs: the six mutants again on the merged tree (fast rows), the 1e-12 base check, then the report with the body.
