main-red-bisect lane — GROUP A report (ten revalue rows + m10_p_lift fixed box). 2 builds, then stopped per the brief.

RESULT: red at PR 7678's merge 9d9de17f0a AND at its first parent 632ec4483d. Per the brief I went back no further, so the turning merge is not named: it is older than 632ec4483d (2026-11-24). The window 9d9de17f0a..39e0a47f54 does not contain it.

TABLE (failure is the FIRST assertion: revalue rows fail `found.drifted == 0` at revalue_corpus.rs:394/513/1244; heat_sink_fins its pinned stop at :708; p_lift "a Fixed axis bound one" at m10_p_lift.rs:585). Value = drifted count (p_lift: margins moved).
row                         632ec4483d  9d9de17f0a  B#142 f767b3f1e9  B#98 128db74224
a_chart_..._tilted_at_zero   50          50          50                52
boss_union                   244         244         244               250
boss_union_apart             228         228         228               234
cut_cylinder                 285         285         285               310
declared_tangency            172         172         172               174
die_chamfer                  322         322         322               446
heat_sink_fins (stop)        1120        1120        1120              1120
measured_web                 39          39          39                41
plate_param                  662         662         662               678
plate_param_apart            466         466         466               478
m10_p_lift fixed box         662         662         662               678
revalue_loft_prism / revalue_mirrors_every_op: green throughout.

READ FROM THE TABLE
- The counts are bit-identical from 632ec4483d through B's #142 (f767b3f1e9, after 39e0a47f54), so no merge in 9d9de17f0a..39e0a47f54 (nor early B) moves these rows at all; the rows were already in this exact state before PR 7678 merged.
- PR 7678 changed no crates/*/src between its first parent and its merge (empty src diff), so its merge and first parent are the same binary for these rows; its "repair" did not make them green at the default eps on main. I did not build 7678's branch head (9d9de17f0a^2) — if the orchestrator wants to know whether the branch itself was green, that is the next probe, then a bisect on main before 632ec4483d.
- m10_p_lift's fixed-box count equals plate_param's drifted count at every build (662, 662, 662, 678): inferred to be the same drift seen through one document (p_lift's fixed box is plausibly plate_param's), so likely one cause for both groups' rows, not established.
- Later moves inside B (already reported): within_band_plane_offset enters the laundered sets at PR 7923 or 8040 (#99/#100), and every count grows a little by #98 — those are second moves on rows already red, not the turn.
- The laundered sets at 9d9de17f0a are carrier_on_surface_1/2, witness_on_surface_1/2 (+ row extras: cut_cylinder's curve_carrier_clear, curve_face_pose_*, rechart_boundary_residual; declared_tangency's tangent_*; plate_param's bool_point_in_solid_plane) — the same set the closed row said 7678 repaired.

NOT ESTABLISHED: the turning merge (older than 632ec4483d); whether 7678's branch head was green; whether p_lift and plate_param share one cause.
Nothing pushed, nothing filed. Logs: /home/user/bisect-scratch/<commit>.log; worktree /home/user/bisect-wt (detached), target /home/user/bisect-target. No jobs left running. Lane done unless you send more.
