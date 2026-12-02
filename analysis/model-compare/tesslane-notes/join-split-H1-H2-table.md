PR 7573 delta-major-2: the H1/H2 table. Measured, nothing repaired. `sweep` overhead is still running and follows in a second note.

TREE: my merge of main, head 65b3569ea2 plus local uncommitted switches. H1/H2 are in `join::census` after the pair loop, with the foot as the split point. BASE: origin/main 985009a7b7.
- H1: split an inside side of F when both its ends are F–G chord points for one G.
- H2: the same, only where G also has such an inside side toward F.

(1) THE THREE-FACE FAMILY, as constructed in the brief.
- Bodies: ball_poled_y(1) less brick((bx,2),(-2,2),(-2,2)) for bx 0.5/0.2/0.8, plus a two-box body (box0.5 less z≥0.5).
- Each met with n·p ≥ 1−h: h 0.003/0.01/0.03/0.08; lat 40..88 step 6, −50, −70; az 0/20/90/300.
- δ 1e9, 1, 0.3, 0.1, 0.03, 0.01, 0.003, 0.001.
- The reference is the base's own mesh at δ 1e-3. Cells where that has fewer than 3 faces are dropped.
- Result: 246 bodies, 1,968 cells at ε 1e-9.

| | <0.02 body | <0.05 | <0.10 | <0.25 | <½ base | least/body | least/base | refused | ≤0 | check_mesh fail |
|---|---|---|---|---|---|---|---|---|---|---|
| base | 0 | 0 | 0 | 21 | – | 0.197 | – | 0 | 0 | 0 |
| head | 3 | 20 | 26 | 138 | 133 | 0.014 | 0.018 | 0 | 0 | 0 |
| H1 | 0 | 0 | 0 | 21 | 34 | 0.197 | 0.381 | 0 | 0 | 0 |
| H2 | identical to head on every cell, byte for byte (fires on none) |

- Head reproduces the reviewer's family: the worst cell is box0.8 h0.03 lat−50 az0 at δ 0.3, 0.018 of base.
- H1 brings every cell's ratio to the body back to the base's floor: its least is 0.197, the base's own.
- H1's 34 under-half-of-base cells, two kinds:
  - (i) 27 cells on 6 bodies (box0.5/two-box h0.003 lat64 az0/az90; box0.5/two-box h0.03 lat52 az300; box0.2 h0.003 lat82 az0). H1 splits the sphere 8→12 triangles but base has 15–16. Ratios: 0.381–0.485 of base, 0.27–0.34 of the body.
  - (ii) 7 cells on box0.2 h0.03 lat76 az90 (δ 0.1–1e9), plus lat70 and lat−70 az90 at δ 0.1. Head and H1 are identical here.
    - The sphere patch comes out of its lane with 2216 against base's 2220 triangles (38 against 44 at lat±70).
    - The pair trigger splits the cap plane 1079→3235.
    - Volume is 0.434 of base (9.66e-4 against 2.22e-3).
    - A plane split cannot move volume, so this is the sphere patch the lane makes on the merged tree, not the trigger.
    - It is not in the reviewer's worst list. I have not yet traced it: it is outside H1 and H2 alike.
- H1 vs H2: they differ on all 2,887 cells where H1 fires. On this family H2 never fires: the cap plane has no inside side both of whose ends it shares with the sphere toward which the sphere is mutual.
- Triangles over the family against head:
  - H1: planes +121.6%, spheres +0.2%, positions +57%.
  - H2: 0.

(2) CONDITIONS (a) and (b), ε default, against base.
- 636-cell class (js_class + js_class_trimmed, 480 cells; snowman cells + coarse, 21 cells):
  - head: 0 refused, 0 flat, 0 negative; least/base 0.363; 2 cells under half.
  - H1: 0, 0, 0; least 0.782; 0 under half; it moves 333 of 480 cells.
  - H2: identical to head.
- Bored ball (90 cells, 81 that base meshes):
  - head, H1 and H2 all hold (a) and (b): 0 refused, 0 flat or negative where base is positive. Base itself is negative on 12 sign −1 cells, and head/H1 are positive there.
  - H1 moves 63 of the 90 cells, with walked-face volumes up or down by up to 14%. Example: r1.3 sign −1 unsplit at δ 1e9: 1.5506 head → 1.3409 H1. There is no truth on this probe.
  - H2 = head.

(3) OVERHEAD, `mesh` default set, ε default, per-call digests with surface kind per patch.
- Coverage: H1 and H2 ran on 572 rows. The head baseline is cut short (killed on the spline-section rows) and pairs 1,432 calls; a full head re-run is queued.
- Excluded from all three runs: `quadric_pair_sections::*`, `the_spline_section_bodies*` and `crossing_rods*`. The first two run 20–37 min each per row in `geom_brep` on merged main (four rows were still going at 37 min). They get their own detached run.
- Triangles by surface kind, head → H1:
  - Plane 201,965 → 525,333 (+160%)
  - NURBS 7,412,648 → 7,412,680 (+32 triangles)
  - Torus, sphere, cylinder, spindle, cone: +0
  - Total +4.1%
- So H1 over-fires on planes and only on planes.
- A cylinder or cone band between two rims does not move under H1: Cyl and Con +0. Its diagonals join two faces, as expected.
- But every plane cap bounded by one curved face splits its fan or CDT diagonals, since both ends are rim points shared with that face.
- H1 fires in 41 compared tests (122 over the whole run). The biggest, by name, all on the plane faces beside one curved neighbour:
  - `curved::tests::a_multiply_carried_iso_side…`: plane 10→18 ×36
  - `lofted_circle::*`: plane 318→902 at δ 1.15e-3
  - `m5_pr11_trimmed::a_wide_tilted_cylinder…`: 49→145
  - `trimmed::collapsed_rows::every_collapsed_side…`: 255→763
  - `perf1_torus_sizing`: 74→198
  - `prisms::rounded_prism…`: 54→150
  - the `patch_memo` rows, the d9 goldens, the mesh8/10 digests, the lone-ring rows
- Gains: none in volume, because a plane piece lies in its triangle. The only geometric gain anywhere is the 32 NURBS triangles (bored ball walls).
- H2 over the whole `mesh` run fires once: `split_rulings::a_thin_d_prism_split_on_every_line_edge…`, 4 sides. Otherwise it is byte-identical to head on every compared call.

(4) REFUSALS FROM `held` ON THE NEW PIECES: none under H1 or H2 (family, class, bored, `mesh` suite).
- One outcome flip from H1 elsewhere: `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it`.
- At δ 2e-8 the whole frustum meshes on head and refuses `UnresolvedWinding` on face 2v1 under H1: a plane-cap piece at the apex with height 1.7e-? under ε. So it is the join's winding read on new plane pieces, not `held`.

(5) ROWS RED (`mesh` default set).
- Head's own reds on the merged tree, read from the H2 run, which equals head except on the d-prism row:
  - `join::tests::every_lane_reads_the_pieces_of_its_split`
  - `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
  - `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`
  - `route_rows::a_body_that_meshes_records_mains_k_stream`
  - `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`
  - These are integration items; the (a)/(b)/(c) list follows the full head run.
- H1 adds 11 reds:
  - `join::tests::the_pair_trigger_splits_where_both_faces_lay_only_shared_points`: its "g lays a point of its own: no trigger" case now fires.
  - `d9_mesh_goldens` ×2 (corpus digests)
  - `revolves::sphere_pole_faces_are_floored…`: 56→80, the wedge's plane faces
  - `route_rows::a_section_tilted_within_the_band…` (pinned bytes)
  - `split_rulings` ×3 (sides split in walked faces: 43, 2, 69 against the pins)
  - `the_one_face_ball::a_wrap_tip_cap…` (bytes)
  - `winding_rows::the_cut_frustum…` (872 thin triangles against the pin)
  - `winding_rows::the_whole_frustum…` (the flip above)
- H2 adds none.

Reading: H1 cures the family and the class, with its least ratio to the body equal to the base's. It does so at the price of splitting every plane face's diagonals whose ends lie on one curved neighbour (+160% plane triangles, no volume gained, one winding flip at δ 2e-8). H2 is the pair trigger in practice: it does not reach the family.

Major-1's memo marker is in the tree (uncommitted until the push), with its row. Next: the `sweep` overhead (head/H1/H2, about 35 min each), then a full head `mesh` baseline, then the integration.
