unit 6 FINAL REPORT, part 1/2. FROZEN HEAD 57dafdda57 (tesslane/rectangle-faces); nothing pushed after it.
UNRENDERED: frames. The render on e5161f7908 died at GUI-4 (main's probe/Space-row, your diagnosis); no [render] commit has landed. On your word after the probe fix merges I merge main and push a [render] commit.

CI on 57dafdda57: lint, app, mesh budget + falsifier, demos, python, sym, viewer/wasm, corrupt input all green. test (kernel) red only on main's three: geom-brep a_circle_of_radius_1500… at ε 1e-12 (seed 0x0796f6bb0d2976dc); slow set topo no_file_outside_the_mint_pins_a_chart_branch; slow set geom-core the_copysign_mint_sites_the_tree_holds_are_these (main's drift: intersect.rs 1→3, arms.rs 5→3, cones.rs and ruling.rs new; my walk.rs entry is already out). Local on 539a86a0d0: mesh 564/564, thin torus included. Sweep's 69 meshing modules: 677/680, the base's 3 topo reds. Not run locally after the 971d021fb2 and 57dafdda57 merges; CI covers them.

1 ACCEPTANCE. Per-face census before the join's split, at δ, 2δ and δ½. Data and compare.py are in measure/unit6 (delete before merge). Base is 5aa54eaf2d (curved lane); final is 539a86a0d0. "Rectangle" means faces the curved lane took. Scale 1 shown; 2δ and δ½ are the same except torus fewer 18 and 5.
mesh:
- Cone 3186: 3183 equal, 3 refusal changed.
- Cylinder 4927: 4923 equal, 1 refused now, 1 meshes now, 2 refusal changed.
- Sphere 2174: 2140 equal, 6 refused now, 2 meshes now, 3 same refusal, 23 refusal changed.
- Spindle 20: all equal.
- Torus 2866: 2857 equal, 7 fewer, 2 refusal changed.
sweep: cone 195, sphere 503, spindle 72 and torus 199 all equal; cylinder 2400: 2399 equal, 1 refused now.
tour: every face equal (1,606 per scale).
NO FACE IS GREATER ANYWHERE.
Fewer: the torus fillet quarter-bands take 2 rows, not 3 (the curved window π/2+5.6e-14 ceiled to 3). That moves the d9 filleted holes 340→228, 353→237, 618→414, 203→137, and split_rulings 34→32.
REFUSED BODIES, with validity at rest (validate/closed/geometric):
- mesh7r1 three_rectangles_with_a_seam_sharing_a_pole: DomainUnread Gap, ok/no/no.
- d9 slit-witness complement: TrimLoopOrientation, ok/no/no.
- loops_the_meridian_guard_admits strutted cap: DomainUnread OuterOpen (was Triangulation); invalid at rest.
- sweep shell10_r2 r2_e2e_axial_door…unmintable: Gap, ok/ok/no.
Meshes now: the d9 face that was UnsupportedCurvedDomain (9 tris); mesh10r1 and mesh10r2; extreme torus at δ 3 (fold read).
Refusal changed: every MeridianFree, SingleColumn and UnsupportedCurved* refusal is now DomainUnread{OuterOpen|Gap} at the lift's door; the one-face-ball slit is SelfTouchingTrimLoop.
Equal: lemons, spindles, walked cylinders and cones, spheres.
Merged-in moves: faces on the chart lane in both columns that moved after the merges (needle funnels and ringed cones greater; lone ring and memo cylinder now refuse; slivered NURBS meshes) come out identical with on_their_rows off, so main or the fold read moved them, not this unit.
Census caveat: the body key ignores stored rows, so as-built and minted collide (the OuterOpen↔Gap flips on one key).

2 RETIRED
- mesh/src/curved.rs.
- walk::loop_polygon and what only it read (walk.rs keeps loop_edges, loop_half_edges, edge_key, sides, overused_identified_edge_in, edge_curve).
- The kind route through props' doors, the split-side and pinch facts.
- chords Reads::Iso and the curved arm; memo lineage and the curved key.
- Eps down to dominates/pad, and the strip-CDT half.
- chart_table::ruled(); Routes::with_trimmed and with_curved.
- Six TessellateError variants (UnsupportedCurvedDomain, UnsupportedCurvedShape, MeridianFreeCurvedFace, SingleColumnCurvedFace, WrapStripTurn, LiftedColumnOff), with pncad-py's tags, stubs and census.
- The dead in-crate witness_bodies mount.
- The census instrument (face_census.rs, the face-census feature, budget::unarmed); `git show 539a86a0d0:crates/mesh/src/face_census.rs` reads it.
NEW: on_their_rows. A singular vertex's chart v takes its row's v, on the copy nearest it. It fixes step-import poleguard halfcap eps7 (PastPole at ε 1e-6) and the football horn cusp at −π (1e0a739211).

3 ROWS MOVED (refusals now at the lift's door)
- iso_rectangle_door; mesh10r1 and mesh10r2 (now mesh).
- mesh11_arc_branch (→ …_lifts_door); mesh12 (minted OuterOpen, as built Gap); mesh12_rim_row_reach; mesh7r1; meridian_free_face.
- loops_with_no_rim: by cause; three rows renamed …_refuses_at_the_lifts_door / a_hemisphere_pair_refuses_at_the_lifts_door.
- the_one_face_ball: cap 0xeafa_4aac_a981_9d9a.
- loops_the_meridian_guard_admits.
- route_rows: three refusals merged into a_swapped_surface_refuses_at_the_lifts_door; washer 0x6360_f267_64a9_ed1a; K stream and bytes; split-side K frustum 0x8636_336d_6838_5261 and bored ball.
- split_rulings eps digests 0x9214_57ba_4e7c_0e2b / 0x0430_0400_b87e_aacf.
- errors roster; all.rs ε inventory (OPS 2, PINNED 6); k_funnel on cone(); patch_memo's curved row retired; probe_review z2 Gap; the_one_slit_band; trimmed tests (cone and torus 30 faces, all on the chart lane); join rows …_on_the_chart_lane.
- Five rows ported from curved's unit tests to swept_faces_split_and_placed.rs, totals (238, 0).
- topo lift_agreement_rows LISTED 5→4; sym copysign table drops walk.rs.
- Gates: bit-identity-debug-only, bare-rounding-sites, display-payload-only (pncad-py 2→1).
Unminted witnesses: keyway, oblique_lens, pole_crossing_half_cap and apex_crossing_bowtie now mint first (d9 *_minted rows). The slit moves, minted, to iso_rectangle_door's a_zero_width_slit_passes_the_door_and_refuses_at_its_complement.
GOLDENS: 22 d9 digests moved. TESS-BUDGET: not re-cut; the sheet is byte-identical in every column, base vs pre-merge after (1,585 rows) and main@1ef08dbb vs final (1,593 rows). FRAMES: pending, see above.
