unit 6, LIFT-READ REPORT. Side branch tesslane/rectangle-faces-lift-read, head 9cc85e7b82. Nothing pushed to tesslane/rectangle-faces.

STEP 1, measured (prints in loop_polygon, since removed):
- Boss sphere 9v5: the rim row is (V, 0.0), stored exactly; joint (−2π, 0) and exit (0, 0) are exact. The meridian images (U 0, U −2π) evaluate their equator ends at v = −2.220446049250313e-16, and that point is the window's v0. CONFIRMED: image end dust, not the lift.
- Donut 5v1: same cause. The rim row (V, 0.0) is exact and the meridians' ends read +2.2e-16. 2v3's ends land exactly, which is why it stayed at 34.
- Lemon 3v1: each pole lies between two column images, so there is no row/column meet and joint_point falls back to the image map. The two pole copies differ by 1 ulp in v. Not the count's cause.
- Lemon, is the BASE folded? YES. The base mesh at 5aa54eaf2d, read at its corners against implicit_outward_normal: for Partial(π+0.5), (2π−0.05) and (π+0.5 at bulge 0.002), every non-axis corner is NEGATIVE (−9.6e-3 at |n| 3.9e-2; −1.0e-3; −9.6e-4). At Partial(π) its two lane triangles lie in the meridian plane, dot exactly 0, a fold under today's read; the join's split repaired them post-join. So the head's cure (6 / 12) is right and the base was wrong.

STEP 2, what changed (one function plus one pin):
- trimmed::loop_polygon: each traversal's first point is Lift::joint_point(i) and its last is Lift::exit_point(i). The image is evaluated at interior chord parameters only. Module and fn docs say so.
- route_rows::an_obliquely_placed_washer_meshes_to_its_pinned_bytes re-baselined 0x6360_f267_64a9_ed1a → 0xdde3_8962_79c8_92a2. Its count is unchanged; its window now reads exact corners, so the lattice nodes move by ulps.
- The flagged items:
  · flatten_traversals' singular case is unchanged in shape: the kept last point is now exit_point. At a pole between two columns that is the image map, as before (the lemon's 1-ulp pole copies stay).
  · Rings: domain_loops hands PlacedRing::lift, so the corners are the placed lift's.
  · Crease snap: still runs on every point, corners included. Not separately exercised; mesh's spline rows pass.
  · Lift::window: not needed. The lane's window is the hull of the exact corners and the interior image points, and mesh calls no Lift::window. Not checked: whether Lift::window's harmonic span box carries end dust of its own.
  · on_their_rows: STOPPED, untouched. It is a second place for a pole joint's chart point: the lift answers the image's end at a column/column pole, and the mesh moves it to the pole row's v. Retiring it into joint_point needs the lift to treat a singular point's row as a held line, a new case in [one-way.places], which is Ev's text.
- Sweep for the shape: in non-test mesh/src, the only remaining pcurve image eval is the interior one in loop_polygon. Blind spot: a read through another method name; grepped `entry_exit_points`, `span_box` and `.eval(`, no other hits.

STEP 3, re-run (census instrument re-applied locally, not committed):
- mesh suite: 566 tests, 565 pass (the washer pin, since fixed).
  · Against the frozen head, 7 census rows moved, all in two in-crate test bodies: a_first_guess_four_times_coarse 1742→1738, 1694→1718, 900→896, 840→852; a_pole_triangle_through_the_axis 378→382, 1808→1824, 824→828.
  · Against base, the rectangle class is as in my report: NO FACE GREATER in the suites.
  · Your probe bodies: boss 26 (= base) and donut 34/34 at δ 1 and 2δ (= base); at δ 0.5 the donut pair reads 38/38. The lemon stays 6 (the cure).
  · Your probe's other greater faces were NOT re-run: I don't have its bodies. Please re-run it on 9cc85e7b82.
- sweep (69 modules): 0 faces differ from the frozen head on 90,822 common rows. Two reds that did not appear in the frozen-head census run: spheres_crossing_off_every_edge::{a_circle_beside_a_pole_builds_though_the_mesher_refuses_it, a_trimmed_face_cut_beside_its_pole_builds}. Both panic inside topo's union, Escalated Coincidence(SectorSide, Moot) on `curve_face_departure`, before any mesh, so mesh cannot reach them. Not run on main.
- tour: aborts at main's klein wall 3 again. The 1,221 face rows before it (407 faces per scale) are all equal to the base.
- ε rows, mesh:
  · 1e-6: one red, route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes, at "the cut builds" (topo union, the same `curve_face_departure` refusal). Not mine by dependency.
  · 1e-12: perf1_torus_sizing::torus_sizing_sweep_is_sound_tight_and_on_the_ideal reads "pinned to stop on limb 2's kernel limit at ε 1e-12, and it passed". It reads the SAME with my commit reverted, so it is not mine (main or the frozen head).
  · Three spline_section_trims rows were OOM-killed locally (the box, twice). They PASS on hosted probe run 47783164840 at 1e-12.

NOT SETTLED:
- The `curve_face_departure` reds: three rows (two sweep, one mesh at 1e-6), all topo union. Not traced, not filed. Yours to place.
- Lift::window's exactness.
- Whether other bodies still have windows an ulp over a multiple from a non-corner source (an interior chord point at an extreme).
- The lemon's 1-ulp pole copies (the image map at a column/column pole).
HEAD: 9cc85e7b82.
