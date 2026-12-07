Unit 6 of the chart lane (`work/tesslane/rectangle-faces-move-to-the-chart-lane.md`; Ev decided its question on PR 8385). Every non-planar face now meshes on the chart lane from its stored lift. The route is plane or chart lane, and nothing else chooses a lane.

This body is restated after review's fix pass and its two delta reads, at `f6df397797` (merged with main at `55ffcb561e`). The commits after it are the closing records: the tracker and log, the review-experiment row (`docs/second-reviewer-log/rows/PR-8613.md`) and the census directory's deletion.

## What changed

- A cylinder or cone face whose outer loop is two rows on coordinate lines, with no ring, is walked (`ruled_walk`). Every other face takes the lattice. Whether a face is walked is read once, from its loops (`walkable`, `straight_sides`). The chart table states the steps, the one-row floor and the pole guard, and says that the floor and the guard belong to the lane, not to the table.
- A lattice boundary's corners are the lift's: `loop_polygon` takes each traversal's first point from `Lift::joint_point` and its last from `Lift::exit_point`, and evaluates the image only at interior chord parameters. Pinned by `a_rim_corner_is_the_lifts.rs`: the boss sphere `[26]`, the donut `[46, 46]` at δ 0.3 and `[34, 34]` at δ 1. Both are red (40 against 26) with the image's end read instead.
- **One plane-or-chart decision.** `tessellate::route_of` is the one place a face's lane is decided from its surface. `Routes` keeps each face's lane, and the chord pass reads it there (`Routes::lane`). `chords::FaceLattice::of` no longer matches `Surface::Plane`; it is called only for chart-lane faces.
  - `Routes::lane(fk)` answers `Some(lane)`, or `None` for a face whose route refused. A key the table never routed refuses `MissingEntity { "face" }`; it no longer reads as "sized". The read this replaced refused the same way, and `chords::tests::a_faces_lane_is_the_routes_and_an_unrouted_key_refuses` pins it.
  - `Lane`, `Route`, `FaceRoute` and `Routes` each still carry something, so all four stay: the memo key's lane, the lift, the K recording, and the table.
  - Other matches on `Surface::Plane` in `mesh/src` decide no lane:
    - `join.rs:346`: a split's cut point on a plane is the straight midpoint (geometry);
    - `memo.rs`: the surface kind hashed into the key;
    - `chart_table.rs`: a plane's analytic row, and the "no spline chart" arms;
    - a `trimmed` unit test, which now reads the route's lane too.
- The route reads each non-planar face's domain before the chord pass. `DomainUnread { OuterOpen | Gap }` is the one refusal of a loop the lift cannot place, and `OuterOpen`'s text names the three cases with no cure (`errors.rs` pins it).
- The boundary helpers are the crate-private `mesh::boundary` (was `pub mod walk`). "The walk" now means only the ruled walk, and mesh's lane is "the chart lane" in every crate's prose. No symbol is renamed.
- `[mesh.sizing]`'s rim-chord bullet is re-worded with the item's sentence; the READMEs and module docs describe one lane.

### Two mesh-side rules that decide a chart point

The lift does not place these points, so the mesh does. Each needed rule is shown by measurement, not by argument.

- **`trimmed::on_their_rows`**: a singular vertex's chart `v` takes its row's `v`, on the copy nearest it. Its doc cites `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md`, the row for moving this into the lift.
  - **Why it is needed:** a spindle's pole is where two `u`-holding images end, and each image's map ends an ulp either side of the row.
  - **Without it:** the thin lemons refuse `SphereTrimShape { PastPole }`. `a_thin_lemons_poles_are_its_rows.rs` pins bulge 0.02 and 0.002, whole and a wedge of π + 0.5, at δ 0.3 and 0.01.
  - **What the base did here:** the retired lane parsed the rims and put a pole on its row by construction. It never read a pole from an image's end, so it had no such place.
  - **Base meshes were folded:** they meshed the thin lemons, but folded at the poles. The negative corner dots were −9.6e-3, −1.0e-3 and −9.6e-4; at a wedge angle of π the dot is 0.
  - **Horns and footballs** mesh with or without the rule.
  - **The nearest copy:** the rule's first draft took the row's `v` on any copy. That put a horn's cusp, read at −π, onto π, and `a_conical_ended_football_revolves`' rows refused `TrimLoopOrientation`. That refusal was the draft's own defect, not a base behaviour this unit fixed; the nearest-copy rule is the fix, and those rows are what pin it.
- **`trimmed::one_location_per_branch`**: a vertex the boundary meets twice on one chart branch is one location. Switched off, `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta` goes red (`DevelopedMerge`), and so do its two unit rows. It is the sibling of `on_their_rows`, and stays.

## Retired

- `mesh/src/curved.rs`, the whole lane.
- `walk::loop_polygon` and what only it read: `carried_by_a_line`, `edge_carrier`, `chart_table::at_a_pole`. What remains of `walk.rs` is `mesh::boundary`.
- The kind route through props' doors, and the split-side and pinch facts.
- In `chords`, `Reads::Iso`, the curved arm and `Lane::Curved`; `FaceLattice::of` no longer takes routes.
- `Routed`, `read_domain`, `Routes::with_trimmed` and `with_curved`. `Routes` now holds each face's lane (`Routes::lane`, above).
- The memo's lineage and the curved key; `Eps` down to `dominates` / `pad`, and the strip-CDT half; `chart_table::ruled()`.
- Six `TessellateError` variants (`UnsupportedCurvedDomain`, `UnsupportedCurvedShape`, `MeridianFreeCurvedFace`, `SingleColumnCurvedFace`, `WrapStripTurn`, `LiftedColumnOff`), with pncad-py's tags, stubs and census.
- The dead in-crate `witness_bodies` mount.
- The census instrument (`face_census.rs`, the `face-census` feature, `budget::unarmed`). `git show 539a86a0d0:crates/mesh/src/face_census.rs` reads it.

## Acceptance: the per-face census

Each row is a triangle count per face before the join's split, at δ, 2δ and δ/2. The runs cover `mesh`, `sweep`'s meshing modules and the tour's budget bodies.

- **Data:** the data and `compare.py` are in `measure/unit6`, which is deleted before merge (the closing commits; it is in the tree at `f6df397797`).
- **Columns:** base is `5aa54eaf2d` (the retired lane). Fix-pass is `7a034270b0`: the corner read, the merge of main at `99b43edb7c`, and F1–F13.
- **Join:** `compare.py` is a strict two-sided join on (test, body, δ, scale, face).
  - A **collision** is a key read twice on one side with different values. Every one is listed in `fixpass-*-compare.txt` and none is counted below. The body key hashes points and faces, not stored rows, so a body as built and its minted twin collide; so does a test that meshes one body twice with different settings.
  - A **one-sided** key is listed by test. It is one of: a test renamed or retired here or added by main, a body that changed, or a body drawn at random per run (`an_annular_tube_through_a_plate`, `review_chamfer_r1_probes`' skewed wedge).
- **Classes:** "rectangle" is a face the retired lane took. "chart" is a face on the chart lane in both columns. Planes are left out.
- **Outside the census:** `step-import`, `pncad-py` and the wild corpus mesh through the same route and were not instrumented; their own rows and digests cover them.

**mesh**: keys 154,264 base / 154,498 fix-pass. Collisions 152 / 52.
- **Renamed and ported tests** are joined across the rename by `compare.py`'s `RENAMES` map: the five rows ported from the retired lane's unit tests to `swept_faces_split_and_placed`, and every row this unit renamed or merged.
- **One-sided keys** with the map: 133 / 367 (5,683 / 5,917 without it).
- **What stays one-sided:**
  - tests this unit added: `a_rim_corner_is_the_lifts`, the two thin-lemon rows, `spline_section_trims`' coarse-δ rod row;
  - tests main added since base: `a_cut_sphere_wedge_meshes`, `chords::tests::near_a_cones_apex…`, `trimmed::tests::a_pole_triangle…`, `probe_review` z2;
  - rows whose bodies changed: the d9 goldens' re-minted witnesses, `loops_the_meridian_guard_admits`' strutted cap, `route_rows`' K corpus and split-side row, `k_funnel`;
  - two retired with the lane, with nothing to map to: `patch_memo`'s curved row, and `curved::tests::an_over_delta_grid…`.

| class | chart | faces | equal | fewer | greater | refused now | meshes now | refusal changed | both refuse alike |
|---|---|---|---|---|---|---|---|---|---|
| rectangle | Cone | 9720 | 9711 | | | | | 9 | |
| rectangle | Cylinder | 15534 | 15453 | 69 | | 3 | 3 | 6 | |
| rectangle | Sphere | 6745 | 6657 | | | 19 | | 63 | 6 |
| rectangle | Spindle | 60 | 60 | | | | | | |
| rectangle | Torus | 8904 | 8848 | 50 | | | | 6 | |
| chart | Cone | 3486 | 3243 | 60 | 25 | | | 45 | 113 |
| chart | Cylinder | 3732 | 3116 | 553 | | | | 6 | 57 |
| chart | Nurbs | 4596 | 4554 | | | | | | 42 |
| chart | Sphere | 1296 | 381 | 645 | 3 | | | 57 | 210 |
| chart | Torus | 513 | 483 | | | | 12 | 12 | 6 |

**sweep** (69 modules): keys 92,187 / 92,721. No collisions. One-sided 1,365 / 1,899.

| class | chart | faces | equal | fewer | greater | refused now | refusal changed |
|---|---|---|---|---|---|---|---|
| rectangle | Cone | 594 | 594 | | | | |
| rectangle | Cylinder | 7866 | 7849 | 14 | | 3 | |
| rectangle | Sphere | 1575 | 1575 | | | | |
| rectangle | Spindle | 216 | 216 | | | | |
| rectangle | Torus | 603 | 603 | | | | |
| chart | Cylinder | 6501 | 6498 | | | | 3 |
| chart | Sphere | 3447 | 1624 | 1810 | 13 | | |
| chart | Cone, Nurbs, Torus, Approx | 5847 | 5847 | | | | |

**tour** (base against the pre-merge after column): 4,818 keys each side. No collisions, no one-sided keys, every face equal. That is 1,606 keys per scale: 1,065 plane and 541 curved, 426 of them rectangle. An earlier note gave a figure of 1,221 equal tour rows; I could not reproduce 1,221 from the data.

What moved, and why. A correction to this body's earlier claims: the earlier "no face is greater anywhere" is wrong and comes out. The reviewer's differential (base against head, its own probe) has 17 thin-lemon wedge faces greater, for the cause given under `on_their_rows`: the base meshed them folded. The strict join here does not show them, because the thin-lemon rows are new tests and their keys are one-sided.

- **Rectangle, fewer**:
  - **mesh torus (50):** the fillet quarter-bands take 2 rows, not 3. The retired lane ceiled a window of π/2 + 5.6e-14 to 3. This moves the d9 filleted holes 340→228, 353→237, 618→414 and 203→137, `split_rulings` 34→32, and `the_one_slit_band`'s fillet row (10 keys).
    - The ported `swept_faces_split_and_placed` rows add 8 keys of a torus band at 2δ (138→112, 140→114). I did not measure whether this is the same window ceiling.
  - **mesh cylinder (69):** `reach_probes`' ringed and tilted-ring rows. **sweep cylinder (14):** `a_tilted_tube`.
    - These are walked faces, whose triangle count is their two rims' chord counts.
    - On main and on head they are equal face for face: `reach_probes` 10,458 of 10,458 counts, and `a_tilted_tube` 228 of 228.
    - So main moved them, through rims shared with the sphere faces it re-chorded. The lane change did not move them.
- **Rectangle, refused now.** The three components of at-rest validity are given as validate / closed / geometric.
  - mesh7r1 `three_rectangles_with_a_seam_sharing_a_pole`: `DomainUnread { Gap }`; at rest ok / no / no.
  - The slit witness, which moved from the d9 corpus to `iso_rectangle_door::a_zero_width_slit_passes_the_door_and_refuses_at_its_complement`. Its complement refuses `TrimLoopOrientation`; at rest ok / no / no. Its other face was refused by the retired lane `UnsupportedCurvedDomain` and now meshes (9 triangles at δ): the rectangle-cylinder "meshes now" 3.
  - sweep shell10_r2 `r2_e2e_axial_door…unmintable`: `DomainUnread { Gap }`; at rest ok / ok / no.
  - `loops_the_meridian_guard_admits`' strutted cap. It meshed on base, 22 triangles at 2δ, and now refuses `DomainUnread { OuterOpen }`. The body is invalid at rest: its loop is open where the strut meets the cap. The retired lane meshed it because it parsed the rims as an iso rectangle without reading whether the loop closes. The lift cannot place an open outer loop, and a body that fails validation should not get a mesh that looks sound, so the refusal is the right answer.
- **Rectangle, refusal changed:** every `MeridianFree`, `SingleColumn` and `UnsupportedCurved*` refusal is now `DomainUnread { OuterOpen | Gap }` at the lift's door. The one-face ball's slit is `SelfTouchingTrimLoop`.
- **Chart in both columns, fewer and greater: main's, not this unit's.**
  - **How it was measured:** main 720795bab8 and this head (the fix-pass code) were each run with an uncommitted print in `mesh::tessellate_impl`. The print meshes every call again at δ, 2δ and δ/2 and lists each face's triangle count, or its refusal. The two outputs are diffed per test. Refusal names are compared, not enum positions: head removed four variants.

  | tests (whole) | face counts equal, main to head |
  |---|---|
  | `reach_probes` | 10,458 of 10,458 |
  | `spline_section_trims` | 2,094 of 2,094 |
  | `quadric_pair_sections` | 1,002 of 1,002 |
  | `winding_rows` | 431 of 431 |
  | `trimmed::tests` | 100 of 100 |
  | `route_rows` | 99 of 99 |
  | `a_remnant_keeps_its_seam` | 81 of 81 |
  | `iso_rectangle_door` | 27 of 33 |
  | `mesh10r1_probes` | 36 of 42 |
  | `mesh10r2_probes` | 33 of 36 |
  | sweep `a_tube_ending_on_a_ball::a_tilted_tube` | 228 of 228 (with the snowman `two_cut_ins` row) |
  | sweep `snowman::a_tilted_slab_against_the_lens` | 324 of 324 |

  - **Rows renamed by this unit** were compared only where the name is the same on both sides.
  - **`route_rows`' K-stream rows** fail on both trees under the print: the print's extra meshing changes the K recording. Their face counts are equal.
  - **The only faces that differ** are the split-child torus faces in `iso_rectangle_door::split_children_partition_the_parent_edges_own_parametrisation`, `mesh10r1_probes::r1_a_reparametrised_split_child_refuses_at_the_fold` and `mesh10r2_probes::m10r2_set_edge_curve_on_a_split_child`. Main's retired lane refuses them `UnsupportedCurvedShape`; head meshes 3v1 / 4v1 to 192 / 190 at δ 0.1. That is this unit's change, and it is the census's chart-torus "meshes now" class (12 rows). Its cause is the reparametrised split-child edge: the retired shape door could not parse it as an iso rim, while the lift reads the edge's stored row and places it.
  - **Example figures**, as 539a86a0d0 / main / head:
    - `a_tilted_tube` 4v3 at δ 0.005: 1502 / 357 / 357;
    - snowman `two_cut_ins` 14v3 at δ 0.001: 1058 / 1008 / 1008;
    - lens 6v1 at δ/2: 1985 / 1996 / 1996;
    - `spline_section_trims` ball-inside 3v1 at δ 0.001: 292 / 126 / 126.
- **Chart in both columns, refusal changed:** mesh cone 45, sphere 57, cylinder 6, torus 12; sweep cylinder 3.
  - With the rename map these include the renamed `mesh11_arc_branch` bowtie and half-cap rows, `route_rows`' swapped surface, `meridian_free_face`'s torus row and `loops_with_no_rim`'s hemisphere pair. Each is the retired lane's shape-door refusal, now `DomainUnread` at the lift's door.
  - The rest were refused by the retired lane's shape door before any lane ran (`UnsupportedCurvedShape`; the census files them as "chart" because their base lane is none). Each now refuses at the lift's door:
    - `errors::two_faces_refusing_differently…`'s cone and sphere faces: `DomainUnread { Gap }`;
    - mesh7r1 `a_pole_crossing_arc…`'s two sphere faces: `DomainUnread { OuterOpen }`;
    - sweep shell10_r2 `…unmintable` 1v3: `DomainUnread { Gap }`;
    - every one is ok / ok / no at rest.
- **Chart in both columns, between `after` and `539a86a0d0`:** the needle funnels and ringed cones (greater), the lone ring and the memo row's cylinder (now refuse), and the slivered NURBS face (meshes). Each meshes the same with `on_their_rows` switched off: the merged code moved them.
- **Spheres, cones and walked cylinders:** equal outside the rows above.

### `lattice_candidates` on the thin lemons (F16)

Columns are dropped on the wedges at a coarse δ. Measured with a temporary print in `lattice_candidates` and at the end of the fold loop, on the thin lemon (bulge 0.02 and 0.002) revolved π, π + 0.5 and 2π − 0.05:

- **At δ 3:** no wedge face lies on one meridian, so the one-row floor does not apply, and `lattice_rows` lays no row.
  - **π:** `nu` = 4 is computed, and its 3 interior column positions are dropped on zero rows.
  - **π + 0.5:** `nu` = 5, with 4 dropped. The window is u ∈ (0, 3.6416), v = ±0.039995.
  - **2π − 0.05:** `nu` = 8, with 7 dropped.
  - Each face then takes the fold cure. π and π + 0.5 take one round with 2 fold points, giving 6 triangles. 2π − 0.05 takes two rounds with 5 points, giving 12 triangles. Every one passes `check_mesh`.
- **At δ 0.3:** every wedge has rows (6, 8 and 14 candidates) and no fold round.
- **Whole lemons:** they lie on one meridian, so the floor gives them one row.

`lattice_candidates`' doc states the no-row case: a range is empty and the computed count is dropped, the candidates are seeds, and the certificate is the guarantee. No worst-triangle row names the spindle arm. `one-element-grid-axes-drop-schedule` lists `lattice_candidates` as a member, and this measurement shows that member live and uncured, so the row reopens: this unit retires the retired lane's members of it and does not close it.

## The lemons at each ε, and who owns each refusal

| lemon | ε 1e-6 | ε 1e-9 | ε 1e-12 |
|---|---|---|---|
| bulge 0.02, whole | builds, meshes | builds, meshes | builds, meshes |
| bulge 0.02, π + 0.5 | builds, meshes | builds, meshes | `DescriptionUncertified`: `AnalyticRung3(KernelLimit { operand: Spindle })` on the cap edge (bound 1.9e-12) |
| bulge 0.002, whole | builds, meshes | builds, meshes | `SliverAxisClearance { ApexEnd }`, margin 4.7e-12 in band [1e-12, 1e-11] |
| bulge 0.002, π + 0.5 | builds, meshes | builds, meshes | the same `ApexEnd` refusal |

The rows stand down by `test_utils::vacuity::stood_down` only on these cells: ε exactly 1e-12; bulge 0.002 on `ApexEnd`; bulge 0.02 in a wedge on the spindle's `KernelLimit`. Any other cell, refusal or ε is red. These and `k_slab` are this unit's only stand-downs. Neither refusal had a row, so I filed one for each:

- `work/lathe/a-thin-lemons-apex-end-clearance-is-in-band-at-1e-12.md` (the sweep door's apex-end decision);
- `work/spiricarm/a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12.md`, which sits beside its `limb-2s-floor-on-a-sheet-reads-the-whole-torus`.

## Frames

Render run 47850759796 on `97479a8958` re-baselined 22 cells (5 commits, merged here). I diffed each cell against its previous committed version, at a pixel threshold of 24/255.

The previous cells are main's renders of 2026-12-02 to 12-06, so a move is this unit's or a main change since then. I did not render main to split them. Every move I looked at keeps the body's silhouette and changes only where facets meet:

- **torusvessel** (12,675 px): the neck cylinder's facet diagonals, seen through the translucent wall, take a different sliver pattern, with a few edge pixels on the torus. It is a walked wall now, at the same rim chords: the tour census has every face's count equal.
- **klein** (422 px): facet lines inside the translucent cone wall; the handle and the outline are unchanged.
- **hollowtorus** (59), **fivewall** (23), **cq_red_cube_blue_cylinder** (55), **nist_ftc_11** (36), **931_OLED** (5), **budfillet** and **lily** (1 each): specks along facet edges.
- **MPR121, hollowring, sheave, teapot, vase**: no pixel over the threshold.
- **The three gui cells** are the editor's node-graph panel ("5 nodes" → "6 nodes", relaid out). That is not a mesh change; the committed cells predate an editor change on main.
- **The montages** follow their cells.

## Rows that moved

Refusals are now raised at the lift's door in these rows:
- `iso_rectangle_door`; mesh10r1 and mesh10r2 (now they mesh).
- `mesh11_arc_branch` (→ `…_lifts_door`); mesh12 (minted `OuterOpen`, as built `Gap`); `mesh12_rim_row_reach`; mesh7r1; `meridian_free_face`.
- `loops_with_no_rim`: by cause. Three rows are renamed `…_refuses_at_the_lifts_door` / `a_hemisphere_pair_refuses_at_the_lifts_door`.
- `the_one_face_ball`: cap `0xeafa_4aac_a981_9d9a`.
- `loops_the_meridian_guard_admits`.

Other rows that moved:
- **`route_rows`:**
  - three refusals merged into `a_swapped_surface_refuses_at_the_lifts_door`;
  - the washer pin is `0xdde3_8962_79c8_92a2` (moved by the corner read);
  - the K stream: frustum 36→24 triangles, `0xfcf5_7c8b_d30c_31ed`; cone run `0x606d_0baf_f125_26f7`;
  - at ε 1e-6, the ball less a slab turned 0.3 refuses. `k_slab` stands down on that one measured cell (x0 0.3, θ 0.3, ε 1e-6, `Escalated` + `SectorSide` + `curve_face_departure`); the same refusal at any other pose or ε is red. The comparison looks bodies up by name;
  - nothing refuses at 1e-12.
- `split_rulings` ε digests `0x9214_57ba_4e7c_0e2b` / `0x0430_0400_b87e_aacf`.
- **Tests that are new or now assert more:**
  - `the_one_slit_band`'s revolved-bands row asserts `off_row_meridian_points > 0`;
  - the fillet row is `a_filleted_holes_one_slit_band_meshes_with_its_slit_points_on_its_row`, and its doc says it lays two rows;
  - `boundary::tests::three_uses_of_an_identified_edge_is_the_defect` is new;
  - `trimmed::tests::on_one_meridian_reads_both_ends_as_one_meridian` is new;
  - `a_thin_lemon_takes_one_row_where_its_steps_ask_none` (16 triangles at δ 10, 2 and 1e9) is red with the floor off;
  - `reach_probes::a_pipe_notched_on_its_seam_meshes_at_every_delta` is new: the pipe less a box cornered on the seam, at z (0.5, 3) and (−0.5, 0.5), meshes and passes `check_mesh` at δ 5e-3, 1e-3 and 2e-4. The retired lane refused its neighbour face `CertificateExceeded` at every δ (`a-seam-cornered-cylinder-notchs-rectangle-neighbour-exceeds-its-certificate`).
- **Housekeeping and ported rows:**
  - the errors roster;
  - `all.rs`'s ε inventory (OPS 2, PINNED 6);
  - `k_funnel` on `cone()`;
  - `patch_memo`'s curved row retired;
  - `probe_review` z2 `Gap`;
  - the trimmed tests (cone and torus, 30 faces, all on the chart lane);
  - the join rows `…_on_the_chart_lane`;
  - five rows ported from the retired lane's unit tests to `swept_faces_split_and_placed.rs`, totals (238, 0).
- **Other crates:**
  - topo `lift_agreement_rows` LISTED 5→4, and it names `on_their_rows` / `one_location_per_branch` among what it cannot see;
  - sym's copysign table drops `walk.rs`;
  - step-import's pole-graze row in `wrap_tip_review_witnesses` asserts the mesh and `check_mesh`, where it was pinned to stop on a fold. That change landed on main first, as PR 8725, since the pin was red there; this branch now differs from main in that file by a doc comment.
- **Gates:** `bit-identity-debug-only` ("chart lane" row), `bare-rounding-sites`, `display-payload-only` (pncad-py 2→1), `loop-boundary-discards` (path).

Unminted witnesses: keyway, oblique_lens, pole_crossing_half_cap and apex_crossing_bowtie now mint first (the d9 `*_minted` rows). The slit moves, minted, to `iso_rectangle_door`'s `a_zero_width_slit_passes_the_door_and_refuses_at_its_complement`.

- **Goldens:** 22 d9 digests moved.
- **Tess-budget sheet:** not re-cut. It is byte-identical in every column between base and the pre-merge head (1,585 rows), and between main@1ef08dbb and `539a86a0d0` (1,593 rows).

## Other programs' paths this touches (`work.py territory --base origin/main`)

There are 99 paths: 56 are double claims (mesh src and tests, which TESSLANE also claims) and 43 are crossings. A crossing is **coupled** when its diff changes a line of code, a pin, a count or a path that has to land with this unit. It is **independent** when every changed line is a comment, a doc comment or blank.

**Coupled:**

| program(s) | paths | why |
|---|---|---|
| pydoor (with bind on mesh.rs) | `pncad-py/pncad.pyi`, `src/tags.rs`, `src/tests.rs`, `src/py/mesh.rs`, `tests/test_binding_census.py` | the six retired variants |
| ciw | `scripts/gates/bit-identity-debug-only.sh`, `loop-boundary-discards.sh`, `bare-rounding-sites.tsv`, `display-payload-only.counts` | paths, the gate row, the count |
| ciw, exch, export, green, importgate | `step-import/tests/poleguard.rs`, `fixtures/poleguard/gen_poleguard.py` | pins (`wrap_tip_review_witnesses.rs`'s pin moved on main in PR 8725) |
| ciw, green | `geom-core/tests/sym_rule_f_rows.rs` | copysign table |
| green | `.config/nextest.toml` | slow-set entries |
| charttail | `topo/src/pcurves/lift_agreement_rows.rs` | LISTED 5→4 |
| origin | `topo/src/live.rs` | path |
| ovoid | `demos/tour/src/lily.rs` | a panic message's lane name |

**Independent** (prose only):
- nearpoint, spiricarm: `geom-brep/src/props/curved.rs`, `props/mod.rs`.
- encl: `patch_bound.rs`.
- ciw, green: geom-brep's `cert1_r1_probes`, `cert1_sphere_polar`, `iso_rectangle_door`, `mesh11_arc_branch`.
- sym: `manifest.rs`.
- step-import: `split_iso_side.rs`, `tier_gate.rs`.
- `stl/tests/common/mod.rs`.
- strut: `sweep/src/test_support.rs`.
- ten sweep tests.
- `topo/src/boolean/slit.rs`.
- boxfinish, measuredoor, tally: `topo/src/props.rs`.
- instr: the two tess-meter probes.

The owning programs' `log.md` files carry dated lines for the moves (`walk.rs` → `boundary.rs`, the retired names). TESSLANE's own open rows that cited `walk.rs` are re-pointed or carry evidence lines.

## The sweep for what the retirement strands

Filed: `work/tesslane/the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller.md` (P3, M). Its hit list is left in place: these are other crates' public API, read only by tests now, on NEARPOINT's and SPIRICARM's ground.
- props' `require_iso_rectangle`, `require_one_chart_branch` and `iso_rectangle_sides`;
- `Pcurve::is_non_iso_form`;
- topo `chart_iso::{traversal_kind, TravKind, iso_side_starts}`;
- `loop_points::loop_pinches`;
- topo `props::loop_edges`, whose doc no longer names mesh;
- tess-meter's `grid_counts` restatements.

The fix pass then swept every crate's prose for the retired lane, by name and by phrase. The phrases were "curved lane", "rectangle lane", "wrap strip", "band columns", "the walk", "shape door", "meridian guard" and "trimmed lane". The sweep rewrote, in present tense:
- mesh's `tessellate`, `sizing`, `props` docs and `loop_edges` doc;
- topo's `lift_agreement_rows`, `props.rs` and `slit.rs`;
- geom-brep's props (`curved.rs` no longer says mesh cites the doors), `patch_bound` and four tests;
- step-import's `split_iso_side`;
- sweep's `test_support` and ten tests;
- stl's common module;
- the tour's lily and torusvessel;
- every `tests/*probes*.rs` header in mesh and geom-brep.

Mesh's lane is "the chart lane" everywhere. Props' own trimmed quadrature lane keeps its name.

The second delta read found sentences this sweep missed, and they are now present tense:
- `the_one_face_ball.rs`'s module doc and two row docs ("the strip");
- `reach_probes`' notched-sphere row ("the shape door decides");
- `route_rows`' tilted-section row;
- `loops_with_no_rim`'s one-seam cone and sphere rows ("wrap strip", "iso side");
- `all.rs`' ε-ledger history (the iso walk's side grouping);
- `review_m2_pr6_walk_shapes`' apex-wedge comment (`unwrap_tie`);
- props `curved.rs`'s door doc ("`mesh`'s swept-rectangle walk is the first"). My earlier report wrongly listed this one as fixed: the F19 pass fixed the module doc and the sphere-parse doc, not this sentence.
- `one_location_per_branch`'s doc now says a traversal's ends come from the lift.

A re-run of `the strip|shape door|wrap strip|rectangle lane|its columns` over every crate's tests, src and READMEs, `docs/` and `tools/` leaves:
- `sweep`'s chamfer and band strips, `viewer`'s and the tour's (other meanings);
- `docs/predicate-dimension-audit.md`'s "the shape door's, `require_iso_rectangle`" (props' door, which still exists);
- geom-brep's mesh11/mesh12 tests on props' shape door (true of props);
- `tools/tess-meter`'s `lib.rs:128` and `r1_mesh5_premise.rs:33, 101, 165`, which describe the retired strip. They are on INSTR's ground and listed in the filed strand row.

**Blind spot:** the patterns match names and set phrases. Prose that describes the retired mechanism in other words ("the strip", "its columns") can still stand, and "the walk" in `planar`, `memo`, `region` and `cdt` means those modules' own walks, which I read and left. `review/` and the `docs/*LOG*` files are left as history.

## Times (local, release)

- **Per face kind, at equal triangle counts:** head over base, best of 20, δ 1e-2 / 1e-3:

  | body | δ 1e-2 | δ 1e-3 |
  |---|---|---|
  | cylinder | 0.70 | 0.81 |
  | cone | 0.98 | 0.91 |
  | frustum | 0.74 | 0.73 |
  | ball | 1.18 | 1.23 |
  | ball wedge | 1.33 | 1.59 |
  | torus | 1.38 | 1.13 |
  | lemon | 1.75 | 1.64 |

  Callgrind on the lemon puts head at 214M instructions against base's 153M. The extra is three things: the fold read on every triangle (10%), `emit` sorting each grid point once per incident triangle before dedup (~12%), and hashing (~5%). Filed as `work/tesslane/the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane.md` (P3, E).
- **`nextest.toml`:**
  - `winding_rows`' whole frustum is re-timed at 0.72–0.90 s alone; its note said 6.23 s.
  - `route_rows`' K stream takes 0.10 s alone and leaves the slow set.
  - Three sweep rows join the slow set: their files were edited for the lane's name, and they are no slower than main's. Fastest of six alone, head against main 720795bab8: 0.331 against 0.404 s, 0.275 against 0.319 s, and 0.246 against 0.263 s.
- **Mesh suite, `-j 4`, before the merges:** base 537.7 s wall (602 tests) → 514.7 s (559 tests).
- **Tour tess-budget:** the head 19m29s against main@1ef08dbb58's 18m55s (+3%). Main itself roughly doubled over `33f05eada4..1ef08dbb58`; that was not bisected and is not this unit's.

## Verification

Hosted CI run 47890273993 on `67a1bf5ec8` (the code head; `1e71195614` and `f6df397797` add test and measurement files only; the run on `1e71195614`, 47898294900, went red in `corrupt input` on topo's varying-seed fuzz row, which is `work/charttail/a-split-reduce-on-a-torn-body-panics-at-pcurves-unreachable-own-loop.md` and not this unit's, before the next push cancelled it):
- **Green:** lint (fmt, clippy, gates), test (app), demos (tour and wild), python, sym, viewer/wasm, corrupt input, step export fixtures, tools, mesh budget and falsifier, interval. The kernel fast-set time check is green.
- **Red:** `test (kernel)`'s slow-set step only, on the three rows inherited from main (red on main 720795bab8 by probe run 47829607533):
  - geom-core `the_copysign_mint_sites_the_tree_holds_are_these`;
  - topo `production_reads_an_edges_curve_only_through_the_view` (`slit.rs:3446` since main's PR 8688, `census.rs:6826`);
  - topo `no_file_outside_the_mint_pins_a_chart_branch`.

Local, release, on the fix-pass code before the last main merge:
- mesh's whole suite: 595/595, every pinned digest included, so E1 moved no mesh;
- `scripts/run-gates.sh` green and `work.py lint` ok on the merged tree;
- `cargo check --tests` clean for mesh, step-import, sweep, geom-brep and topo.

## Open at review

- The census's body key cannot tell a minted twin from its as-built body. The collisions are listed rather than resolved.
- The walk's shape is parsed twice (`walkable` / `Rows::of`): filed as `work/tesslane/a-walked-faces-shape-is-parsed-twice.md` (P4, M), not changed here.
- The thin-lemon wedge's dropped columns at a coarse δ: `one-element-grid-axes-drop-schedule` reopens on them (F16 above).
- tess-meter's probes describe a retired lane (in the filed strand row).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
