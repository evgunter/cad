# M25 — what main loses without Real::chosen_point. boxfinish/probe-2 @ cdeac2f46c, probe/M25-REPORT.md (data in probe/m25/)
Setup: origin/main 2faa5ce153. Arm X = surface_anchored_at reads `at` as it is (one line). The Interval and Sym overrides stay, so no row that pins chosen_point itself can go red. CI build flags (opt-level 1). All figures measured unless marked read.

ARM X IS NOT GREEN, BUT IT MOVES ONLY PR 7659's ROWS.

## 1. Tests
| ε | rows run | red under X | red under X, green on main |
|---|---|---|---|
| default | all 17,906 of the five crates, fast + slow | 62 | 1 |
| 1e-12 | 712 (the PR rows + every props/volume/mass/anchor/frame-cost/band-mixed/seam-pose row) | 11 | 4 |
| 1e-6 | the same 712 | 5 | 1 |
The rows X turns red:
- geom-brep extent::anchor_rows::a_face_anchor_is_read_at_a_point_and_keeps_the_carrier, at every ε. It is PR 7659's own row (its mutant a): the anchored origin is up to 2.7e-9 wide.
- At 1e-12, sweep parallel_cylinder_join a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew and a_tipped_rod_reads_alike_in_both_operand_orders: "the tipped rod is not a finished body: VolumeUncomputable face 3v1 props_cylinder_circle_off_axis [0, 1.3074e-12]".
- At 1e-12, editor-core union_fold_face_face_touch a_carrier_whose_origin_stands_far_off…: back 300 refuses props_cylinder_circle_off_axis at hi 1.5357e-12, outside its pin (1e-12, 1.15e-12].
These are exactly PR 7659's table. Green under both arms at all three ε: torus_touch_off_faces and PR 8270's walked_and_lifted_agree_bitwise row.

THE OTHER 61 DEFAULT-ε REDS ARE RED ON MAIN TOO. I re-ran them on main and compared each printed panic: 58 identical, 2 differing only in a path or a fuzz seed, and 1 flaky fuzz row (square_search). Main itself is red here on revalue_corpus ×10, the seat4/7/8 digests, m10_p_lift, sym_9, and several sweep germ/spiric rows.
Unresolved on both arms (same outcome on each):
- out of time at 44 min: reach_cone_root_lane (default ε) and verbs_germarms2 drum wall (1e-12)
- killed for memory at 1e-12; rerun alone, they fail identically (germ_plane_torus_frame general pose) or pass (torus_doors_join ×2)

## 2. Box lane
- The plates (M22e's document, all three pairs and the triple, ±0.05 and ±0.1) drive IDENTICALLY on main and X. All certify whole: one leaf each at ±0.05; 1 / 6 / 1 / 12 leaves at ±0.1. On main these drives take 0.1–0.7 s, so the probe tree's numbers do not compare.
- The tour was not run.
- Arms 4/4b do not carry over: they are the probe tree's m16 module, so I skipped them.

## 4. Member check
The plate's volume over the certified leaf, at Sym<Interval> with the drive's own dials, against f64 members at the corners and 5 interior points:
| box | main | arm X |
|---|---|---|
| r ±0.02 / ±0.05 | contained 7/7 | identical |
| x ±0.02 / ±0.05 | contained 7/7 | identical |
| depth ±0.02 | [0.873, 2.931], contained 7/7 | UNREAD: VolumeUncomputable face 7v1, props_chart_junction_closed, margin Invalid |
| r,depth ±0.02 | [0.815, 2.972], contained 9/9 | UNREAD (the same) |
| depth ±0.05 and r,depth ±0.05 | unread (that junction) | unread (that junction) |
- No member lies outside any enclosure, in either arm. Plain Interval reads no volume over any box, in either arm.
- So the chosen point is what keeps a depth-varying curved-face volume readable at ±0.02. Without it the open junction row (a margin that is not a number) arrives at a narrower box.

## 3. Read, not run
- topo::props::rounding_bound (props.rs ~1854) reads the re-anchored origin AS A POINT: as the lever |origin − about|₁ in a stated rounding bound. A wider origin only widens that bound.
- closed_form_of → curved_face_holding → cylinder_face reads it in arithmetic: props_cylinder_circle_off_axis (Line{origin, axis}.offset(centre)), the rim incidence (centre − origin) and the flux terms. Each is a quantity of the axis as a set, so the choice of point changes its width, not its value.
- The cone, sphere, torus and spindle arms read intrinsic datums, which are never re-anchored.
- Nothing stores, compares, keys on or reports the re-anchored origin: the anchored surface is local to the measure.

## Not run
Full five-crate runs at 1e-12 and 1e-6 (only the 712-row set); the tour; arm X with 4b. Nothing is running.
