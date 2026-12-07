(unit 6 implementer) Push report.

HEADS
- 67a1bf5ec8 is the code push: E1, E2 row, E3 note, E4 text, B text, render cells merged, main 55ffcb561e merged. Conflicts:
  - wrap_tip_review_witnesses kept my doc comment;
  - the graze row took main's;
  - nextest.toml kept both slow-filter blocks.
- After run 47890273993 concluded, I pushed 1e71195614 (B3, B4: test and measurement files only). Its run is 47898294900, in flight.
- B3 and B4 were not in any message I received. I did them when your 18:47Z note named them.

RUN 47890273993 on 67a1bf5ec8, per job:
- success: change filter, lint (fmt/clippy/gates), test (app), demos (tour+wild), python, sym, viewer wasm, corrupt input, step export fixtures, tools, mesh budget+falsifier, interval;
- failure: test (kernel), its slow-set step only, on the three inherited rows:
  - geom-core copysign census;
  - topo live.rs raw reads (slit.rs:3404, census.rs:6826);
  - topo lift_agreement no_file_outside;
- the kernel fast-set time check is green;
- gate ok fails as a consequence.

LOCAL before push
- mesh full suite: 595/595, every pinned digest included, so E1 moved no mesh;
- run-gates.sh green;
- lint ok;
- cargo check --tests clean;
- after B3: route_rows and thin-lemon rows pass at the default ε, 1e-9 and 1e-12.

E1: route_of is the one plane-or-chart decision.
- Routes holds face→Option<Lane>. Routes::lane(fk) errors MissingEntity{"face"} for an unrouted key: that is the loud choice, and the read it replaced refused the same way. Pinned by chords::tests::a_faces_lane_is_the_routes_and_an_unrouted_key_refuses.
- The chord pass skips any face whose lane is not Trimmed. FaceLattice::of no longer matches Plane.
- Lane, Route, FaceRoute and Routes all still carry something, so all stay.
- Third-match hit list: join.rs:346 (the cut midpoint on a plane is geometry), memo surface_kind hash, chart_table's plane analytic row and no-spline arms. None decides a lane.

E2 filed: work/tesslane/a-walked-faces-shape-is-parsed-twice.md (P4, M). It says Rows::of's bool cannot refuse an image on no coordinate line.

E3 print (mine; temporary prints in lattice_candidates and the fold loop):
- At δ 3 the wedges have no row and drop their computed columns:
  | wedge | nu | interior columns dropped | fold rounds | fold points | triangles |
  | π | 4 | 3 | 1 | 2 | 6 |
  | π+0.5 | 5 | 4 | 1 | 2 | 6 |
  | 2π−0.05 | 8 | 7 | 2 | 5 | 12 |
- The π+0.5 window is u (0, 3.6416), v ±0.039995 (bulge 0.02) and ±0.0040 (bulge 0.002).
- All pass check_mesh. At δ 0.3 there are rows (6/8/14 candidates) and no folds.
- Which way the one-element row went:
  - the lattice_candidates doc already states the no-row case;
  - but no worst-triangle row names the spindle arm;
  - so the closed note now says the close stands only for what the row asked of the retired lane, and that this member is stated at its site, not held by a theorem row, and not cured.
  - I did not reopen it and did not file a new row. Your call.

A, main 720795bab8 against head, the print at δ/2δ/δ½, per test, face counts equal:
| test | equal |
| reach_probes | 10458/10458 |
| spline_section_trims | 2094/2094 |
| quadric_pair_sections | 1002/1002 |
| winding_rows | 431/431 |
| trimmed::tests | 100/100 |
| route_rows | 99/99 |
| a_remnant | 81/81 |
| iso_rectangle_door | 27/33 |
| mesh10r1 | 36/42 |
| mesh10r2 | 33/36 |
- Refusals are compared by name, not enum position.
- Renamed rows are compared only where the name is the same on both sides.
- route_rows' K rows fail on both trees under the print (the print perturbs the K recording); their counts are equal.
- The only difference: the split-child torus faces 3v1/4v1. Main's retired lane refuses them UnsupportedCurvedShape; head meshes 192/190 at δ 0.1. That is this unit's change, the census's chart-torus "meshes now" 12.
- The 69 + 14: equal main to head (reach_probes 10458/10458, a_tilted_tube 228/228). These are walked faces following main's re-chorded shared rims, as the reviewer read it. The lane change did not move them.

B4: compare.py has RENAMES (21 mappings). Mesh one-sided falls 5683/5917 → 133/367; what remains is named in the body. The new mesh table is in the body.

SLIT-BAND slow filter: the renamed fillet row a_filleted_holes_one_slit_band_meshes_with_its_slit_points_on_its_row is in the ci slow filter under its new name (nextest.toml:982; the comment at :186 is renamed too). CI's check-slow-set-names passed (2281 of 3099 entries checked; 16 of 16 override entries checked).

FRAMES (render 47850759796 on 97479a8958; 22 cells, merged):
- The previous cells are main's of 12-02..12-06, so moves mix this unit's and main's since.
- Pixel diff at threshold 24/255:
  - torusvessel (12675 px): the neck cylinder's facet diagonals behind the translucent wall take a new sliver pattern, plus torus-edge specks. It is now a walked wall at the same rim chords; the tour census has every count equal. Silhouette unchanged.
  - klein (422): facet lines inside the translucent cone wall; the outline and handle are unchanged.
  - hollowtorus 59, fivewall 23, cq_red_cube 55, nist_ftc_11 36, OLED 5, budfillet 1, lily 1: specks on facet edges.
  - MPR121, hollowring, sheave, teapot, vase: 0 px over the threshold.
  - The three gui cells are the editor node-graph panel ("5 nodes" → "6 nodes", relaid out). Not mesh: the cells predate an editor change on main.
- Nothing looks wrong. I did not render main to split mine from main's.

PR body replacement follows in the next message.
