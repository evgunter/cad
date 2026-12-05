RECTANGLE-MEASURE second pass, final. Branch tesslane/rectangle-measure @ 148358f851, base dfa1b3c780 (= main 9fc42bd473). Tables in measure/rectangle-lanes/: follow-up.md, cones-mesh.md, cones-sweep.md; raw data in data/.

## Corrections to the brief
1. "Rows off" removes the cone arm's `lattice_rows` only. `reach_graded`'s fold-guard rows stay in. On full-turn frusta those rows are what is left of the gap (1.1–1.9×, below).
2. Population (a) also holds 1860 cone cells on the walked lane. The walk lays no lattice, so rows off moves none of them; they are kept apart.
3. Part 3 works from the corrected refusal list I sent earlier. Most of the faces it names refuse on the curved lane too.
4. The runs leave out sizing_theorem_rows::round_inputs_never_refuse, as the first pass cut it short.

## The switches
- `CAD_MESH_CONE_ROWS_OFF=1`: in trimmed.rs the cone gets no `lattice_rows`.
- `CAD_MESH_POLE_LEAST=1`: `repeat_columns` adds 1 where it would double. Used for part 2 only.
- The shadow run is three-way:
  - A is main.
  - B has rectangles on the chart lane.
  - C is B with the cone rows off.
  - A face that refuses in C goes back to rows on (non-rectangle) or back to the curved lane (rectangle), and C is run again. The refusing run's lane notes are kept.
- Release build, median of 3.

## 1. Cones (mesh, base δ; 2δ and δ/2 in the tables)
Groups: α < 5° first. Then the apex ratio, least over greatest distance from the apex over the face's mesh points: 0 means the face reaches the apex, and the cut for "near apex" is 0.1.

**(a) Cone faces the chart lane takes on main: rows on (main) against rows off**

| group | cells | refuse with rows off | of those that mesh: tris median / total |
|---|---|---|---|
| rest | 95 | 43 | median 1.00, p90 1.67, total 1.13 |
| through the apex | 92 | 42 | median 0.10, total 0.044 |
| near apex | 32 | 7 | median 0.18, total 0.061 |
| α < 5° | 30 | 3 CertificateExceeded + 3 FoldedTriangle | total 0.037 |

- Refusals, cause read at the raising site (trimmed.rs retry loop: `refine.round` answers None at the budget's end; debug run, data/mesh-cone-refusals-debug):
  - 286 cells: CertificateExceeded with corr_rounds = 6 = MAX_CORRECTION_ROUNDS, after 98+ points added. bound/δ median about 7, max 94.
  - 40 cells: FoldedTriangle after 6 fold rounds (fold_rounds 6).
  - Where they are: 293 in reach_probes, 6 in winding_rows, 3 in split_rulings.
- Rows off adds correction points on 30 "rest" faces: up to 6 rounds and 1603 points.
- No face is over δ(1+1e-9) by the sampled distance, in either population.
- Time with rows off against rows on (median of per-face ratios): rest about 2×, through the apex about 0.2×.
- sweep (a), base δ: 9 "rest" cells, 3 refuse CertificateExceeded. All 13 through-apex cells refuse CertificateExceeded.

**(b) Cone rectangles: curved lane, then chart lane rows on, then chart lane rows off**

| group | faces | rows on: median / total | rows off: median / p90 / total |
|---|---|---|---|
| rest | 338 | 9.6 / 24.5 | 1.000 on every face |
| through the apex | 133 | 6.3 / 19.0 | 1.000 on every face |
| near apex | 76 | 4.7 / 13.3 | 1.00 / 1.90 / 1.58 |
| α < 5° | 96 | 31.6 / 107 | 1.00 / 1.875 / 1.10 |

- The leftover in the near-apex and α < 5° rows is reach_graded's one row on full-turn frusta: sizing_rows 0, rows 1, no correction or fold points.
- 50 cells have curved nu 9 against chart nu 8.
- Rows off in (b): no new refusals, no correction rounds, no folds, nothing over δ. Time against the curved lane is 1.15–1.44×.
- sweep (b): 195 faces, rows off 1.000 on every one.

**The arm doc's sentence** (a face ending near its apex "holds triangles truly past δ" without rows): with the correction on, those faces do not mesh past δ. They refuse typed when the correction budget runs out: 49 of 124 through-apex or near-apex (a) cells at base δ. The ones that mesh certify within δ.

**The four questions**
- Needle frusta: with both switches on, the_whole_frustum… passes; it no longer allocates 5.4 GB. quadric_pair_sections::a_loops_edges… still aborts on allocation, so that one is not the cone rows. Not traced further.
- split_rulings::a_cone_band_shorter… still refuses SphereTrimShape DevelopedMerge with rows off. A rowless cone still goes through the development: `developed_runs` and the CDT plane run before the lattice is laid.
- Pins, mesh release, both switches on against the first switch alone (34 failed):
  - 40 failed.
  - New: 9 reach_probes rows, split_rulings::a_run_anchored_by_the_apex_on_a_needle…, and winding_rows::the_cut_frustum… (CertificateExceeded 6.9e-4 against 1e-4).
  - No longer failing: curved::tests::a_split_then_placed…, join::tests::a_side_from_a_cones_apex…, issue685 ×2, the_whole_frustum.
- ε runs, the difference only:
  - 1e-6: switches off, 588 passed. Both on, 37 failed: the default-ε 40 less quadric_pair_sections::a_loops_edges…, reach_probes::a_quarter_turn_needle_funnel…, and split_rulings::a_cone_band_shorter….
  - 1e-12: switches off, 4 already fail (d9 goldens ×2, the_one_slit_band, perf1_torus_sizing). Both on adds 35, all within the default-ε 40.

## 2. The pole count
Read from the code. A sphere pole face's pole entry has copies at both ends of the u box, so `nu - 1` columns stand between them. Exactly one column means `nu = 2`, so 3 is the least count the guard accepts.

| nu | least accepted | repeat_columns (doubled) | pole_columns (curved) |
|---|---|---|---|
| 2 | 3 | 4 | 3 |
| ≥ 3 | nu | nu | nu |

- Every pole face whose ratio was not 1 has curved 3 against chart 4: mesh 422 cells, sweep 20, tour 72 (cells, at all three δ).
- Run to confirm, debug with CAD_MESH_POLE_LEAST=1 on revolves, the_one_face_ball and placed_balls: the nu=2 cells take 3 columns and 42/24/54 triangles, equal to the curved lane; dev/δ is at most 0.82. Every other sphere face is equal, as before.

## 3. Bodies behind the refusals: builders and tiers (data/at-rest-probes.txt)
Each body ran through topo::validate, validate_closed and validate_geometric, and through the finish (test_support::validate_completed).

Hand-placed Euler operators in test helpers, none valid at rest:
- one_circle_cut (common/witness_bodies.rs), for the sphere cap over a disc and the two rim-only caps: tiers 1–2 ok; tier 3 refuses ChartSingularityNotAVertex{North, Interior} and JoinableVertexAtRest.
- one_circle_cut for the cone apex cap: tier 3 refuses LoopRoleInverted, CurvedSenseInverted and JoinableVertexAtRest.
- one_circle_cut for the one-rim cylinder: tier 3 refuses LoopRoleInverted and JoinableVertexAtRest.
- All four outer lifts wind once in u (Deck u:1). That is the OuterOpen.
- Torus on one meridian (loops_with_no_rim): tier 3 refuses EssentialCyclesUnpaired and JoinableVertexAtRest. Its lift winds Deck v:1.
- One-seam cylinder: tier 2 refuses ScaffoldingStrutVertex. It stores no pcurve, hence LiftGap.
- Strutted cap (cap_with_a_spur): tier 2 refuses ScaffoldingStrutVertex. On main in debug it panics the census at δ 0.2; that is the filed row.
- D9 corpus `slit`: witness_bodies::slit, hand Euler. The corpus entry is not finished on purpose: d9_mesh_goldens' doc says "their digest is the refusal". Tier 2 refuses ScaffoldingStrutVertex. Minted, it still refuses tier 2, and the chart lane answers TrimLoopOrientation.
- Slit ball (the_one_face_ball): a public ball(), then split_edge and mef. Tier 3 refuses DescriptionNotAdjacent, ScaffoldAtRest and TiedVertexUnread×2.
- patch_memo re-charted: a finished body put through set_face_surface by the test helper `recharted`. Tier 3 refuses Pcurve Unminted{face 4}. The finish passes, because it would mint. The chart lane reads no stored row (LiftGap); the curved lane meshes it with 44 triangles.

Valid at rest:
- wrap_tip_hemisphere's seamed cap: all tiers ok. It meshes on the chart lane with 480/50/24 sphere triangles at δ 0.01/0.1/0.2, equal to the curved lane.
- **Thin lemon** (sweep, profile → public revolve → AtRestBody): tiers 1–3 ok. Its one Spindle face's outer lift has winding Deck(0,0) and Harmonic rows: u phase 0 and 2π, v phase ±0.00447 with winding −1/+1, params (0, 0.00894). It is the one body found that is valid at rest and still fails on the chart lane (the census panic, the filed row).
- Extreme torus (public revolve): refuses FoldedTriangle on the chart lane only at δ ≥ r. Not run through the tiers.
- split_rulings cone band: not probed.

## Not measured
- sweep with both switches as pins.
- The cause behind quadric_pair_sections' allocation.
- The (b) cells with curved nu 9 against chart 8.
- A variant with reach_graded off too.
- The tour and wild runs for this pass.
- Fold notes in the main shadow are taken only from the run that meshed; the refusing run's notes come from the debug re-run.
- No rows filed in this pass.
