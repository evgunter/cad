(unit 6 implementer) NEW PR BODY for 8613, verbatim below. Per standing rules I have not edited the PR. The file is /tmp/claude-0/s/107892946918/scratchpad/pr-body-new.md on my box.

Unit 6 of the chart lane (`work/tesslane/rectangle-faces-move-to-the-chart-lane.md`; Ev decided its question on PR 8385). Every non-planar face now meshes on the chart lane from its stored lift. The route is plane or chart lane, and nothing else chooses a lane.

This body is restated after review's fix pass, at `97479a8958`. Frames: the render run on `97479a8958` is in progress; the frames that move are read in a later edit of this body.

## What changed

- A cylinder or cone face whose outer loop is two rows on coordinate lines, with no ring, is walked (`ruled_walk`). Every other face takes the lattice. Whether a face is walked is read once, from its loops (`walkable`, `straight_sides`). The chart table states the steps, the one-row floor and the pole guard, and says that the floor and the guard belong to the lane, not to the table.
- A lattice boundary's corners are the lift's: `loop_polygon` takes each traversal's first point from `Lift::joint_point` and its last from `Lift::exit_point`, and evaluates the image only at interior chord parameters. Pinned by `a_rim_corner_is_the_lifts.rs`: the boss sphere `[26]`, the donut `[46, 46]` at δ 0.3 and `[34, 34]` at δ 1. Both are red (40 against 26) with the image's end read instead.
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
- `Routed`, `read_domain`, `Routes::with_trimmed` and `with_curved`. `Routes` is now `{ refused }` with `sizes(fk)`.
- The memo's lineage and the curved key; `Eps` down to `dominates` / `pad`, and the strip-CDT half; `chart_table::ruled()`.
- Six `TessellateError` variants (`UnsupportedCurvedDomain`, `UnsupportedCurvedShape`, `MeridianFreeCurvedFace`, `SingleColumnCurvedFace`, `WrapStripTurn`, `LiftedColumnOff`), with pncad-py's tags, stubs and census.
- The dead in-crate `witness_bodies` mount.
- The census instrument (`face_census.rs`, the `face-census` feature, `budget::unarmed`). `git show 539a86a0d0:crates/mesh/src/face_census.rs` reads it.

## Acceptance: the per-face census

Each row is a triangle count per face before the join's split, at δ, 2δ and δ/2. The runs cover `mesh`, `sweep`'s meshing modules and the tour's budget bodies.

- **Data:** the data and `compare.py` are in `measure/unit6`, which is deleted before merge.
- **Columns:** base is `5aa54eaf2d` (the retired lane). Fix-pass is `7a034270b0`: the corner read, the merge of main at `99b43edb7c`, and F1–F13.
- **Join:** `compare.py` is a strict two-sided join on (test, body, δ, scale, face).
  - A **collision** is a key read twice on one side with different values. Every one is listed in `fixpass-*-compare.txt` and none is counted below. The body key hashes points and faces, not stored rows, so a body as built and its minted twin collide; so does a test that meshes one body twice with different settings.
  - A **one-sided** key is listed by test. It is one of: a test renamed or retired here or added by main, a body that changed, or a body drawn at random per run (`an_annular_tube_through_a_plate`, `review_chamfer_r1_probes`' skewed wedge).
- **Classes:** "rectangle" is a face the retired lane took. "chart" is a face on the chart lane in both columns. Planes are left out.
- **Outside the census:** `step-import`, `pncad-py` and the wild corpus mesh through the same route and were not instrumented; their own rows and digests cover them.

**mesh**: keys 154,264 base / 154,498 fix-pass. Collisions 152 / 52. One-sided 5,683 / 5,917.

| class | chart | faces | equal | fewer | greater | refused now | meshes now | refusal changed | both refuse alike |
|---|---|---|---|---|---|---|---|---|---|
| rectangle | Cone | 9597 | 9591 | | | | | 6 | |
| rectangle | Cylinder | 14286 | 14214 | 69 | | | | 3 | |
| rectangle | Sphere | 6607 | 6519 | | | 19 | | 63 | 6 |
| rectangle | Spindle | 12 | 12 | | | | | | |
| rectangle | Torus | 8826 | 8794 | 32 | | | | | |
| chart | Cone | 3417 | 3213 | 60 | 25 | | | 6 | 113 |
| chart | Cylinder | 3555 | 2945 | 553 | | | | | 57 |
| chart | Nurbs | 4596 | 4554 | | | | | | 42 |
| chart | Sphere | 1170 | 325 | 617 | 3 | | | 15 | 210 |
| chart | Torus | 501 | 483 | | | | 12 | | 6 |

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

What moved, and why. Corrections to this body's earlier claims: the earlier "no face is greater anywhere" is wrong and comes out, and the thin-lemon wedges are not a greater list of their own here.

- **Rectangle, fewer**:
  - **mesh torus:** the fillet quarter-bands take 2 rows, not 3. The retired lane ceiled a window of π/2 + 5.6e-14 to 3. This moves the d9 filleted holes 340→228, 353→237, 618→414 and 203→137, and `split_rulings` 34→32.
  - **mesh cylinder (69):** `reach_probes`' ringed and tilted-ring rows.
  - **sweep cylinder (14):** `a_tilted_tube`. Its 4v3 sphere face is one of the chart rows below that main moved, and all of that test's per-face counts are equal between main and head.
  - The mesh cylinder rows were not measured main against head. They come from the same ringed bodies whose chart faces main moved.
- **Rectangle, refused now.** The three components of at-rest validity are given as validate / closed / geometric.
  - mesh7r1 `three_rectangles_with_a_seam_sharing_a_pole`: `DomainUnread { Gap }`; at rest ok / no / no.
  - The d9 slit-witness complement: `TrimLoopOrientation`; at rest ok / no / no.
  - sweep shell10_r2 `r2_e2e_axial_door…unmintable`: `DomainUnread { Gap }`; at rest ok / ok / no.
  - `loops_the_meridian_guard_admits`' strutted cap. It meshed on base, 22 triangles at 2δ, and now refuses `DomainUnread { OuterOpen }`. The body is invalid at rest: its loop is open where the strut meets the cap. The retired lane meshed it because it parsed the rims as an iso rectangle without reading whether the loop closes. The lift cannot place an open outer loop, and a body that fails validation should not get a mesh that looks sound, so the refusal is the right answer.
- **Rectangle, refusal changed:** every `MeridianFree`, `SingleColumn` and `UnsupportedCurved*` refusal is now `DomainUnread { OuterOpen | Gap }` at the lift's door. The one-face ball's slit is `SelfTouchingTrimLoop`.
- **Chart in both columns, fewer and greater: main's, not this unit's.** Main 720795bab8 and this head were measured with an uncommitted per-face print in `mesh::tessellate`. Each triple below is 539a86a0d0 / main / head:
  - sweep `a_tube_ending_on_a_ball::a_tilted_tube` 4v3 at δ 0.005: 1502 / 357 / 357.
  - sweep `snowman::two_cut_ins_on_one_face` 14v3 at δ 0.001: 1058 / 1008 / 1008.
  - Across both tests, all 228 per-face counts are identical between main and head.
  - The same print, meshing also at 2δ and δ/2:
    - sweep `snowman::a_tilted_slab_against_the_lens` (12 of the 13 sweep "greater" rows), 6v1 at δ/2: 1985 / 1996 / 1996. All 324 per-face counts are identical between main and head.
    - mesh `spline_section_trims::a_ball_centred_inside_a_cylinder_wall` 3v1 at δ 0.001: 292 / 126 / 126. All 252 per-face counts are identical between main and head.
- **Chart in both columns, between `after` and `539a86a0d0`:** the needle funnels and ringed cones (greater), the lone ring and the memo row's cylinder (now refuse), and the slivered NURBS face (meshes). Each meshes the same with `on_their_rows` switched off: the merged code moved them.
- **Spheres, cones and walked cylinders:** equal outside the rows above.

### `lattice_candidates` on the thin lemons (F16)

Nothing is dropped. Every thin-lemon face gives `nu` = 5 (the wedge) or 8 (whole) on one row or more: 1–2 rows at δ 0.3, and 11–12 at δ 0.01. The one-row floor is the reason there is always a row. No row was filed against the closed `one-element-grid-axes-drop-schedule`.

## The lemons at each ε, and who owns each refusal

| lemon | ε 1e-6 | ε 1e-9 | ε 1e-12 |
|---|---|---|---|
| bulge 0.02, whole | builds, meshes | builds, meshes | builds, meshes |
| bulge 0.02, π + 0.5 | builds, meshes | builds, meshes | `DescriptionUncertified`: `AnalyticRung3(KernelLimit { operand: Spindle })` on the cap edge (bound 1.9e-12) |
| bulge 0.002, whole | builds, meshes | builds, meshes | `SliverAxisClearance { ApexEnd }`, margin 4.7e-12 in band [1e-12, 1e-11] |
| bulge 0.002, π + 0.5 | builds, meshes | builds, meshes | the same `ApexEnd` refusal |

The rows stand down by `test_utils::vacuity::stood_down` on exactly these two refusals at 1e-12 and are red on any other. Neither refusal had a row, so I filed one for each:

- `work/lathe/a-thin-lemons-apex-end-clearance-is-in-band-at-1e-12.md` (the sweep door's apex-end decision);
- `work/spiricarm/a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12.md`, which sits beside its `limb-2s-floor-on-a-sheet-reads-the-whole-torus`.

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
  - at ε 1e-6, the ball less a slab turned 0.3 refuses: `k_slab` pins `Escalated` + `SectorSide` + `curve_face_departure` and stands down, and the comparison looks bodies up by name;
  - nothing refuses at 1e-12.
- `split_rulings` ε digests `0x9214_57ba_4e7c_0e2b` / `0x0430_0400_b87e_aacf`.
- **Tests that are new or now assert more:**
  - `the_one_slit_band`'s revolved-bands row asserts `off_row_meridian_points > 0`;
  - the fillet row is `a_filleted_holes_one_slit_band_meshes_with_its_slit_points_on_its_row`, and its doc says it lays two rows;
  - `boundary::tests::three_uses_of_an_identified_edge_is_the_defect` is new;
  - `trimmed::tests::on_one_meridian_reads_both_ends_as_one_meridian` is new;
  - `a_thin_lemon_takes_one_row_where_its_steps_ask_none` (16 triangles at δ 10, 2 and 1e9) is red with the floor off.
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
  - step-import's pole-graze row in `wrap_tip_review_witnesses` asserts the mesh and `check_mesh`, where it was pinned before.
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
| ciw, exch, export, green, importgate | `step-import/tests/wrap_tip_review_witnesses.rs`, `poleguard.rs`, `fixtures/poleguard/gen_poleguard.py` | pins |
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

Hosted CI on `97479a8958`:
- **Green:** lint, app, mesh budget and falsifier, demos (the tour runs through at ε 1e-12 with main's klein fix merged), python, sym, viewer/wasm and corrupt input. The kernel fast-set time check is green.
- **Red:** `test (kernel)`'s slow set, on three rows that are main's (red on main 720795bab8 by probe run 47829607533):
  - geom-core `the_copysign_mint_sites_the_tree_holds_are_these`;
  - topo `production_reads_an_edges_curve_only_through_the_view`, which names `slit.rs:3404` and `census.rs:6826`, code this unit does not change;
  - topo `no_file_outside_the_mint_pins_a_chart_branch`, where `ops_gate_finding_set_rows` is 2 against 1.

Local:
- mesh: `errors` and `route_rows` 16/16;
- the thin-lemon rows;
- the three sweep rows timed above;
- the attribution runs: `a_tilted_tube`, the two snowman rows and the spline_section_trims row pass on both main and head.

## Open at review

- The census's body key cannot tell a minted twin from its as-built body. The collisions are listed rather than resolved.
- tess-meter's probes describe a retired lane (in the filed strand row).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B3QmZnX3DsdHJoe1G5
