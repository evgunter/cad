(join-split implementer) The corrected PR body for 7573, in full (also on disk at /home/user/js/pr-body-final.md):

**A side two faces both make, and a side of a triangle two faces both lay on only the points they share, is split where the patches join, once, in every patch that has it inside, at the foot on that face's own surface of the side's straight midpoint; the three rules that predicted the face across retire.**
Unit: `work/tesslane/the-mesh-cures-a-side-two-faces-can-both-make-three-ways.md` (decided on PR 7485; the foot and the pair trigger ruled on this PR after the review of `24ee9a28fb`).

## The defect and the cure

Two faces that share two boundary chains can each make, as an inside edge of its own triangulation, the same straight side between a point of one chain and a point of the other: an edge of four triangles. Three rules answered it by predicting the face across: the trimmed lane's CDT arms inserted a point and rebuilt (`UnclearedSharedSide` past the budget), the walk cut the side where the face across could reach it (`may_make`), and the rectangle lane had no rule, so the census at the join refused (`OverusedSide`). Each read its neighbour, and the patch memo's key carried the faces across. And where two faces are closer than δ, each can lay nothing but the points they share over one region, so their patches cover it with the same points and the mesh encloses nothing there: main's sphere arm kept the snowman's cap off its plane only because its shared-side insert put a sphere point on such sides.

Now no lane reads anything about the faces across its edges. What the split is for is the mesh's shape where two patches meet; it promises no volume.

- **The census is the join's** (`mesh::join::census`, called in `tessellate_impl` before any patch is placed), on shared ids. A face splits a side it has inside (two of its triangles on it, no chord of its own boundary along it) where:
  - the side is used past twice per chord carrying it (`join::overused`, the one spelling of that rule, which `tessellate::joined` reads too); or
  - **the pair trigger**: the side is a side of one of the face's triangles all of whose corners are chord points the face F shares with one face G (an end of a chord segment of an edge whose two faces are F and G), and G has such a triangle toward F. It reads nothing of G but shared ids and its patch's triangles' corners, and no ε.
  A face whose boundary chord carries the side keeps it. Nothing is meshed again, no patch is chosen, nothing reads storage order; a triangle with two sides split takes its diagonal from mesh-id order, a function of the body and δ.
- **The split is the face's** (`join::split`, its point `join::point_at`): the foot on the face's own surface of the side's straight midpoint (`geom::Surface::foot`), read back to the chart on the copy nearest the side's chart midpoint. One rule on cylinder, cone, sphere and ring torus, in place of the chart midpoint, the cone's development and the singular-end rule; at an apex or a pole the foot is the singular-end rule's point. A spindle sheet and a spline face have no foot in closed form and keep the chart midpoint, by surface kind, said at the site; so does a side whose midpoint has no single foot (on an axis, at a centre). A plane splits at the straight midpoint, its foot, and its pieces lie in their triangle's plane, inside it: no certificate or fold to read. Every curved piece is held to the face's own certificate (`ChartRow::cert`) and, on an analytic face, to its fold (a split piece is not a lattice triangle, so the rectangle lane's reason to read no fold on its own does not reach it; the `folds` flag is gone), and to the winding read where the face joins the mesh (`[mesh.winding]`). A failing piece refuses the face typed. No ε is read.
- **An end at a singular point is one end whatever `u` its copies carry**, so a side from a cone's apex on the rectangle lane (one chart vertex per column) splits; any other end must be one chart point in both triangles, and two triangles holding it at two would be a seam's sides, which the census never splits.
- **A patch is a function of its face and δ.** Each lane notes the chart corners of its triangles on a side it could split as it pushes them (`join::Book::push`). A memo hit carries them. A patch the join split names no memo entry (`PatchKeys::unstore`, which panics on a face it was not given), so nothing cached against the entry (the pick index's tables) is served for it.
- **`OverusedSide` is no longer a refusal.** A patch uses a side at most twice unless its own lane folded its triangulation over it; a side still overused after the split is a lane's or the join's bug and panics (`[failure.taxonomy]` row 4). The variant leaves `mesh`, the Python binding and its tag inventory, and so does `UnclearedSharedSide`.

Beside it, two things every cure needs:

- **The coincident-end floor** (`chords::coincident_end_floors`, after the short-loop floor). Two edges joining one vertex pair are never both chorded to the one segment between them. Where two or more are one chord each, every one that is not a line takes two.
- **The fold cure** (`trimmed`'s winding census). Every folded triangle gets a point inside it and the face is rebuilt, on its own named budget `MAX_FOLD_ROUNDS` (6), beside refinement's `MAX_GRID_RETRIES` (6). A fold left after six rounds refuses `FoldedTriangle`. Its fold read is now `validate::wound_against` at `validate::centroid`, the one spelling every lane and the split read; the reading is unchanged (a zero dot or a NaN is a fold), and no mesh moved with it. Measured, not guarded: a face that meshes took at most three rounds.

## What retires

- **PR 7198's rule on the CDT arms**, with `TrimPolygon::faces_holding_side`, `UnclearedSharedSide` and `TrimmedFace::across`.
- **The walk's cut**, with `may_make` and `trimmed::faces_across`. `walk_face` no longer takes the chord pass.
- **PR 7241's memo-key entry**: `EdgeInputs::across` and its fold, and `ChordPass::across`. The chord pass's holders are read only by the census.
- **The cone's development as the split's point**, `join::side` (one spelling: `walk::edge_key`), the hand-copied shared-side walks (one: `join::shared_sides`), `join::Wound` (now `tessellate::Wound`, beside `PatchVertex`).
- `lib.rs`' sentence on a patch's purity: a patch is a function of its face and δ, and the join adds the split points.

## What moved, against the merge-base `dd8e70198d`

A per-call, per-face digest of every `tessellate` call (triangle count and an FNV of the placed corners, each face), `CAD_FUZZ_SEED=1`, the merge-base against this head, the default ε. Rows renamed here are paired by name.

**`mesh`** (14,000 calls; 13,867 identical; 19 outcome flips; 114 calls with moved faces):

| row | calls | what moved |
|---|---|---|
| `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` | 46 | 14 `OverusedSide` → meshes (the unsplit 1.05 ball); walked faces lose 436 triangles in all (main cut 15 to 69 a cell; now 15 to 25 a cell where the join splits) |
| `split_rulings::no_walked_triangle_has_an_edge_a_neighbour_makes` | 12 | the walked face −88 (main's cut gone) |
| `route_rows::a_split_side_body_records_the_walks_decisions` | 2 | the frustum wall 132 → 46 |
| `reach_probes::a_cone_sliver_between_two_plane_faces_meshes_manifold` | 24 | each cone face loses what main's insert added and its plane neighbour gains the split's (+436 net) |
| `reach_probes::a_rod_sliver_between_two_plane_faces_meshes_manifold` | 7 | +3,676 (the pair trigger on the sliver) |
| `reach_probes::crossing_rods_mesh_manifold` | 8 | −116 |
| `reach_probes::a_ball_less_a_half_space_under_its_pole_meshes_manifold` | 1 | +8 |
| `reach_probes::a_ringless_cone_face_near_its_apex_meshes_sound` | 2 | +36 |
| `reach_probes::a_needle_funnel_cut_at_its_apex_refuses_typed` | 6 | δ 2·10⁻⁴ `UnclearedSharedSide` → `FoldedTriangle`; δ 3·10⁻⁵ `FoldedTriangle` → meshes; δ 10⁻³ 2806 → 2810 |
| `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | 3 | `FoldedTriangle` → meshes (the near-pole tube, the fold cure) |
| `trimmed::tests::a_side_two_faces_make_is_split_with_no_retry` | 2 | `UnclearedSharedSide` → meshes |
| `faces_that_bound_no_region::a_lens_of_two_short_arcs_meshes_at_a_coarse_delta` | 2 | each spline face 6 → 4 (its insert gone, one side split) |
| `d9_mesh_goldens` (both rows), `trimmed::collapsed_rows` (four rows) | 60 | spline walls beside a pinned corner lose the spline arm's insert: −2 to −24 a face, the join splitting nothing; re-pinned with a base run |

**`sweep`'s meshing modules**: 3,617 calls; 3,530 identical; 0 outcome flips; 87 calls with moved faces. 934 of 935 pass on both trees; the one red is the merge-base's own (`bisector_nodes::the_near_node_poses_at_the_witness_band`).

| row | calls | what moved |
|---|---|---|
| `bisector_nodes`, 8 rows (a rod against a bore; a seam from twice the root band; an edge near a node; an oblique seam; equal cylinders with meeting axes; slanted bores; the family re-posed; two crossing bores) | 70 | trimmed cylinder faces lose the shared-side insert's points: −2 to −8 a face, −1,088 in all, the join splitting nothing; the slanted bores' pinched difference gains 8 where the pair trigger fires |
| `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | 10 | the cap of height 0.001: [18, 6] → [16, 16] at δ 4·10⁻² to 10⁻², [24, 8] → [22, 22], [27, 9] → [25, 25], positive at 0.66 to 0.69 of its volume at both latitudes (the merge-base's 0.73 to 0.78; `24ee9a28fb` was flat at −60°) |
| `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds` | 6 | the unit ball's face beside the pole 56,524 → 31,428 and 47,175 → 15,725, the 0.3 ball's 544 → 314 and 501 → 167; every op still passes `check_mesh` and the row's volume and outward reads |
| `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` | 1 | four faces +22 each (the fold cure's points) |

The 131 modules are those whose source names `mesh::`; 64 of them reach `tessellate` in a run (the reviews' 65 and 68 count the same thing by their own reading). Two runs of one tree paired every key (0 unpaired over 3,617 calls), so the 52 unpaired keys a review saw did not recur here.

**The tour's tessellation budget** (`scripts/tess_budget_sweep.sh --sizing-only`, then `tess-lint` against `docs/tess-budget-data/tess-budget-baseline.csv`, as the nightly runs them): clean, no scene grew. Against the merge-base's own sweep no face of the tour moves its triangle count (1,677 faces); the 58 faces that differ from the committed baseline (cut at `35e3f168825b`) differ on the merge-base alike.

**At the merge of main.** Main's `lift_probes::a_ring_that_is_one_vertex_bounds_no_area` pinned `EmptyLoop` for a wall holding a lone-vertex ring; that refusal came from the trimmed lane's walk over every loop of the face (`trimmed::faces_across`), which this PR retires. A plain `tessellate` then meshed the wall (closed by `check_mesh`, its volume rising toward the body's with δ) while `tessellate_with` still refused in the memo key's own walk. The two doors must answer alike, so the key reads past a lone-vertex ring as the lanes do (`memo::FaceInputs::gather`), and the row asserts the wall meshes to the same bytes through both at δ 0.1, 10⁻² and 10⁻³. The item that owns the other call sites (`work/tesslane/mesh-walk-refuses-a-face-holding-a-lone-ring.md`) carries a dated line. Main's rowless cylinder arm merged over the fold cure: on a cylinder the trimmed lane now lays no row and refines on its certificate, and a fold there gets a point inside it like any other.

## The foot, and what tells it apart

Over every side the `mesh` suite's patches could be asked to split (a local instrument, the default ε; the filed row on pieces that would fold carries the table):

| | sides | a piece folds at the chart midpoint (the development's on a cone) | at the foot |
|---|---|---|---|
| cone, the walk and the trimmed lane / the rectangle lane | 37,968 / 136,812 | 687 / 10 | 0 / 0 |
| sphere, the trimmed lane / the rectangle lane | 95 / 3,494 | 75 / 8 | 0 / 0 |
| torus, the rectangle lane | 13,622 | 46 | 16 |
| cylinder, the rectangle lane | 961,197 | 6 | 6 (the same point) |
| an apex or pole end | 28,082 | 0 | 0 |

No piece falls under winding resolution under either. **The foot is not what recovers the lost bodies**: with the pair trigger on, the chart midpoint loses no body of the thin-cap class either (0 refusals, 0 flat, 126 of 636 cells within 5% of the foot's volume). It lands on this table, on being one rule of three, and on reading no frame, so it does not depend on where a face's chart puts its pole. Under the chart-midpoint mutant over the whole `mesh` suite, two rows red, `join::tests::a_side_splits_at_the_foot_of_its_straight_midpoint` and the every-ε digest of `split_rulings::the_join_splits_the_same_at_every_eps`; no outcome and no triangle count changes (over `sweep`'s meshing modules too: points move in 10 rows, no outcome, count or pin changes). **Body-level witnesses, found by a half-hour search** (caps of the ball less a box reaching toward the pole and meeting the box's face too, latitudes 62° to 72°, heights 0.02 to 0.08, four azimuths, δ 1 to 0.01; and pairs of unit balls near a pole; 704 cells): three cells refuse `FoldedTriangle` at the chart midpoint and mesh at the foot, all three-face caps where a side both faces make is split beside a triangle the pair trigger does not cover: height 0.03 toward latitude 68°, azimuth 0°, δ 0.1 (0.656 of the body's volume at the foot), and height 0.05 toward 70°, azimuth 20°, δ 1 and 0.3 (0.582). They join `snowman::a_cap_thinner_than_delta_encloses_its_volume`, which reds under the chart midpoint at all three ε. None of the 704 changed outcome the other way.

## Relations and the rows that pin them

| Relation | Row | Red when |
|---|---|---|
| Every lane reads the pieces of its split, through `split` | `join::tests::every_lane_reads_the_pieces_of_its_split` (every inside side split, `FORCED`: the walk and the rectangle lane on the bored ball, the trimmed cylinder, sphere and torus arms, a memo hit), `…a_side_from_a_cones_apex_splits_on_the_rectangle_lane`, `…a_split_piece_that_folds_refuses_its_face` | pieces unread (`held` not called): all three red |
| A piece that folds refuses its face | `join::tests::a_split_piece_that_folds_refuses_its_face` (two triangles on a torus face, wound with it; the foot's piece turns over) | the fold read off for pieces |
| A side from an apex splits on the rectangle lane | `join::tests::a_side_from_a_cones_apex_splits_on_the_rectangle_lane` | ends compared by chart bits alone (it panics, as the reviewer's forced census did) |
| `held` alone | `join::tests::held_reads_a_piece_on_its_certificate_and_its_fold`, named as the unit row it is | — |
| The split point is the foot | `join::tests::a_side_splits_at_the_foot_of_its_straight_midpoint` (cylinder, cones of 0.1 to 1.2 on both nappes, sphere, torus, across the seam; an apex and a pole end; a spindle sheet keeps its chart midpoint); the cap row's witnesses | the chart midpoint |
| The census splits inside and a boundary keeps its chord | `join::tests::the_census_splits_inside_and_a_boundary_keeps_its_chord` | the holders unread |
| The pair trigger | `join::tests::the_pair_trigger_splits_where_both_faces_lay_only_shared_points` (both faces lay only shared points: each splits its diagonal; one lays a point of its own, or a triangle reaches two faces: nothing) | the trigger off; either face's half of it unread |
| A cap thinner than δ encloses its volume | `sweep`'s `snowman::a_cap_thinner_than_delta_encloses_its_volume`: the snowman's cap at latitude ±60°, δ 10⁹, 1, 4·10⁻² … 4·10⁻³, and caps of height 0.03 at ±75°, two azimuths, δ 0.3 … 9·10⁻³; 30 cells, volume within the body's and above half of it (measured 0.663 to 0.961); the foot's three witnesses at their measured 0.656 and 0.582; the three-face cap the trigger does not reach at its measured 0.238 | the pair trigger off (the cap at −60° goes flat); the chart midpoint (the witnesses refuse `FoldedTriangle`) |
| The shell thinner than δ meshes and encloses its volume | `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`: both signs, unsplit and seam-split, δ 3 to 0.03, as built and in two placements, 84 cells, each within the body's volume and above 0.45 of it (measured 0.523 to 0.897 at three ε) | the floor off; the census splitting nothing |
| A split patch has two triangles more per point | `split_rulings::holds_the_relation` in every `split_rulings` row; the bored ball's points pinned 15 to 25 a cell | — |
| The split is a function of body and δ | `split_rulings::the_join_splits_the_same_at_every_eps`: one digest at three ε | the chart midpoint (its digest moves) |
| What the join makes of two spline faces | `faces_that_bound_no_region::a_lens_of_two_short_arcs_meshes_at_a_coarse_delta`: `check_mesh`, one split point a face at one position, 4 and 4 triangles | the split off |
| Two faces that make one arc's sides mesh with no retry | `trimmed::tests::a_side_two_faces_make_is_split_with_no_retry` | the census splits nothing |
| A split patch names no memo entry | `memo::tests::a_patch_split_where_the_patches_join_names_no_entry`; `editor_core`'s `resolve::pick::tests::a_patch_split_where_the_patches_join_is_built_every_picture` | `unstore` not called |
| The fold cure | `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`, `reach_probes::a_needle_funnel_cut_at_its_apex_refuses_typed` | any fold refuses at once |

## The ε inventory

`the_eps_inventory_is_pinned` moved by carriers only: `join.rs` 0 → 2 and `tessellate.rs` 2 → 3. No read moves: a piece's verdict is the certificate's own (`cert::FaceVerdict::read`), as the lanes' triangles are. The foot reads no ε (`Surface::foot`'s directions are exact-zero tests) and is read back to the chart in closed form, not through `chart_point`'s band.

## Measured, and what the measurements did not cover

- **The thin-cap class**: a face thinner than δ whose boundary is one closed chain shared with one neighbour. Caps of a ball and of a ball less a box (heights 10⁻³ to 0.1, latitudes ±90° to 0, four azimuths), lenses of two spheres (on and off the axis), a cylinder segment and a cone's tip, δ ten times the thickness to a tenth, plus δ 1 and 10⁹: 636 cells at three ε, identical across ε. On the merge-base none is flat. On `24ee9a28fb` 34 were flat and 31 refused where the merge-base meshed (the join's own piece check, near a pole). Here none is flat, negative or refused; the least is 0.363 of the merge-base's volume. `check_volume` passes on every cell, and every flat or under-half cell of `24ee9a28fb` sat at δ ≥ 3h, where its bound (δ × area ≥ 12 × volume) is vacuous. A torus sliver did not build.
- **The three-face cap** (a cap that also meets the box's face) is outside what the trigger reaches: it meshes positive at 0.238 of the body's (the merge-base's 0.656), pinned as measured.
- **Trigger triangles with no inside side**: a point at the foot of the centroid was measured behind a switch and fired on nothing (`mesh` whole, the class, the bored ball); it was not run over `sweep`, and it does not land.
- **Sides that could be split and never were**: the torus's 16 and the cylinder's 6 folding pieces above; a face refuses typed if a second patch ever makes one (filed: `work/tesslane/a-side-the-join-could-split-has-a-piece-that-would-fold-or-fall-under-winding-resolution.md`, amended with the foot's table).
- **The pick memo.** A split patch names no entry; the lost table hit is filed (`work/tesslane/a-patch-the-join-splits-is-never-a-memo-hit-for-the-pick-index.md`).
- What `tessellate` owes a body thinner than δ is before the owner on PR 7592; this PR answers only where the patches join.
- **At δ itself** (the sizing unit's target, `UNPROVED_HEADROOM` 1.0), `reach_probes::crossing_rods_mesh_manifold` refuses `CertificateExceeded` once the shared-side insert retires; it meshes at the headroom this unit ships at.
- **`test (kernel)`'s red** on hosted CI is a fast-set time bar on `shell8_r2_probes::r2_three_solids_on_one_sphere_chart_open_additively` (1.056 s against 1.0 s; 2.72 s on the base and 2.27 s on the head by a reviewer's timing): not this diff's.

## Verification

On the pushed tree (`c58b8f5294`, after main's merge), locally, `CAD_FUZZ_SEED=1`:

- `cargo fmt --all --check` and the benches': clean. `python3 scripts/work.py lint`: ok. `scripts/run-gates.sh`: clean.
- The lint job's clippy step, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`: clean. The doc gate, `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`: clean.
- `cargo clippy -p mesh --all-targets --features budget -- -D warnings`: clean; `cargo nextest run -p mesh --features budget`: green. `cargo clippy -p pncad-py --features python --all-targets -- -D warnings`: clean.
- `mesh` whole with the slow set (`--ignore-default-filter --run-ignored all`): 575/575 at ε 10⁻⁹, 10⁻⁶ and 10⁻¹².
- `sweep`'s meshing modules: 937/938; the red is main's own `bisector_nodes::the_near_node_poses_at_the_witness_band`, red on the merge-base too.
- `editor-core`'s pick rows: green. The three tools roots (`k-lint`, `tess-lint`, `tess-meter`: fmt, clippy, tests) and the tour and wild demos (fmt, clippy, `cargo nextest run --cargo-profile ci-tour --profile ci`): green; run here because the change filter skips both jobs on hosted CI.
- The viewer's two slow rows (`display_budget`, `review_pick_r2`): 12/13; the red is `display_budget::no_delta_renders_as_a_number_a_delta_cannot_be` (a δ of 4.94·10⁻³²¹ mm renders as `5e-321`), which arrived with main's merge (main changed that file since the merge-base); no file under `viewer` differs from main, and the pre-merge head passed all 13.
- `pncad-py`: the tag rows and the binding census pass; one row red, `prose_census::tests::every_site_this_census_cannot_decide_is_named_with_its_reason`, on two sites of `crates/topo/src/boolean/mod.rs` (`BooleanError`), a file this diff does not touch.
- Hosted lint runs fmt, clippy and the doc gate again (main's lint gate is fixed).

## §5 sweep

**Shape 1, a lane reading a face across its edges.** Grepped `crates/mesh/src` for `face_of_half_edge`, `twin`, `holders`, `across`, `sides_of`, `EdgeSides`, `he_plus`/`he_minus` in code lines. `chords.rs` reads an edge's two faces to size its shared chord (the one chord rule) and records the holders for the census: kept, by design. `trimmed.rs` and `walk.rs` read their own half-edge's direction. Blind spot: a lane could reach a neighbour through the `Body` by a query none of these names.

**Shape 2, a cache keyed on a patch-memo identity.** `StoredPatchId`/`PatchKeys::stored` consumers: `editor_core`'s `PickMemo::table` and `keep_tables`, both covered by the withheld id.

**Shape 3, text crediting a retired rule** (pattern: `keeps no side|keep no side|may make|neighbour can make|UnclearedSharedSide|OverusedSide|shared-side (insert|cure)|walk's cut|faces_across|may_make|arms' insert`, over `crates`, `work`, `docs`, `scripts`, `.config`). Fixed: `memo.rs`' `StoredPatchId`, `PatchKeys` and `stored` docs and `tessellate.rs`' `Tessellation` doc (a split patch has an entry and names none); `reach_probes`' four rows renamed to what they pin (`a_cone_sliver_between_two_plane_faces_meshes_manifold`, `a_rod_sliver_between_two_plane_faces_meshes_manifold`, `a_ball_less_a_half_space_under_its_pole_meshes_manifold`, `crossing_rods_mesh_manifold`) with their docs and `.config/nextest.toml`'s slow-set lines; `winding_rows.rs`' band row; `split_rulings.rs`' `interior_points`, `holds_the_relation` and its assert text; `sweep`'s `tilted_sphere_pair.rs` near-pole row and `snowman.rs`' shared-ear comment; `lib.rs` and `tessellate::joined`'s doc on what a side overused after the split is; the open needle-funnel item's title. Left as history: closed items, logs and review records that describe the rule as it was.

## TESSLIE's rows

- `trimmed::tests::a_shared_side_the_budget_leaves_refuses_typed` → `a_side_two_faces_make_is_split_with_no_retry`.
- `patch_memo::the_trimmed_lane_misses_when_only_the_face_across_an_edge_changes` → `the_trimmed_lane_hits_when_only_the_face_across_an_edge_changes`.
- `memo::tests`' rows for the faces across' identity structure and for an edge that becomes a seam are deleted with the field; `errors.rs`' message rows for the two retired variants too.
- Evidence added (theirs, open): `work/tesslie/the-shared-side-rule-on-the-spline-arm-has-no-witness.md`, `work/tesslie/memo-per-lane-input-lists-are-held-by-prose.md`.

## Filed and closed

- **Filed:** the two items above.
- **Closed:** `a-strip-against-a-neighbour-holding-both-rims-makes-an-edge-of-four-triangles` (held by the shell row) and `a-walked-sides-reach-exclusion-is-read-only-by-the-walk` (moot).
- **Evidence added:** the near-pole circle and needle-funnel items.

## What still refuses

- The needle funnel's upper half at δ 10⁻³ and 2·10⁻⁴: `FoldedTriangle`.
- `spheres_crossing_off_every_edge` beside its pole: `FoldedTriangle`, as on the merge-base.
- The near-pole circle's `ChordBudget` cells.
