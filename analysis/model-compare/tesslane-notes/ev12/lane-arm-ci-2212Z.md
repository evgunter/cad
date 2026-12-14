(lattice-node-out) Step 3, the one-division arm over the ci set and the pole map. Measured. Probe @ 3698966ee2. Arm: `LANE_DIV=1 LANE_COLS=1 LANE_NOGUARD_SEAM=1`, removal off / signed / wide. Baseline: removal off, no hack. Walked faces are logged now.

FIRST, a defect of my own found and fixed. Division points were `TAU*k/n`, which lands one ulp below 2π at k = n, and the columns used the same formula. That gave 16 reds: 10 UnresolvedWinding slivers at a seam, between a column or rim point at 6.283185307179585 and the vertex at 2π. With u = TAU·(k/n), exact at k = 0 and k = n, they are gone. Controls unchanged by the fix: 0 rounds and the same triangles; I re-checked the ci set only, so the controls rest on the earlier build.

ci set (424 rows), red beyond the baseline's 2, the same set under off / signed / wide:
- MOVED PINS, 3:
  - route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes (bytes and streams);
  - route_rows::an_obliquely_placed_washer_meshes_to_its_pinned_bytes;
  - the_one_face_ball::a_wrap_tip_cap_meshes_off_its_rim (mesh bytes).
- A PROBE ARTIFACT, 1: patch_memo::the_trimmed_lane_misses_when_a_pcurve_changes_and_hits_when_a_plane_does, "only the wall reads its pcurves", left [0, 1], right [1]. My arm reads every analytic face's lift, which this row counts.
- A REAL CHECK FAILING, 1: review_m2_pr6_checkmesh_audit::survives_seam_weld_no_bitwise_duplicate_positions, "bitwise-duplicate mesh position (1.9258345746955987, −0.5, −0.5395935423140485)".
  - INFERRED, not traced: a division point minted on a rim evaluates to the 3-D position of an existing vertex or point whose u is not bitwise the division's.
- The δ row is red under off only, as expected, and the eps inventory is my scratch module.

Outcomes, per face, against the baseline:
- No face that meshes today refuses under the arm, under any removal spelling. No face that refuses today meshes.
- The pole map is identical to the baseline under off (no rims there: 39 mesh + geometry, 9 Folded, same triangles). Signed and wide change 18 cells' triangles, through the removal only.
- 5–7 ci keys could not be paired: those are the red rows above, which stopped early.

"Meshes with removal, refuses without": EMPTY. Signed and wide fire only where they fired before: the δ row's sphere, and the pole map.

Rounds:
- One face's correction rounds rise: a_wide_tilted_cylinder 3v1, 0 → 1, at one δ.
- No fold round rises anywhere.
- That is the one correction appearing only under the arm.

Triangles, ci, faces that mesh in both, before → after (faces changed):
- sphere 105,201 → 105,307 (21)
- torus 81,322 → 81,422 (11)
- cylinder, lattice 7,350 → 7,546 (62)
- cylinder, walked 50,304 → 50,615 (123)
- cone, lattice 21,353 → 22,385 (5)
- cone, walked 3,119 → 3,487 (116)
- other 28,964 unchanged
- Largest single-face ratios: walked cylinder 2.0 (2 → 4); walked cone 2.0 (1 → 2); torus 1.33 (48 → 64, join every_lane 8v1); lattice cylinder 1.33; lattice cone 1.18 (4,604 → 5,424, the cone through its apex); sphere 1.17.

Per rim (DIVRIM, 1,987 rims; DIVBODY, 1,249 body meshings):
- 1,509 rims keep their count; 478 gain points.
- Item-(5) bodies: r1_probe / r2_bytes rims go 25 → 44, 37 → 44, 44 → 44 (the designer's prediction, "44, 44, 44, 44 where the cut gave 104", CONFIRMED). issue896: 8, 11, 13 → 14 each (the cut gave 30). a_wide_tilted_cylinder: n 100–114, rims e.g. 20 → 22, 79 → 80.
- Shortest end piece as a fraction of the step: 93 rims under 0.05, 107 under 0.1, 159 under 0.25.
  - The smallest: 0.0000 on patch_memo's cylinder, whose rim end sits 1e-11 from π by that row's own construction. A joined end is never ε-compared, so the piece is kept.
  - Then 0.0027 on survives_axis_touching_wedge_angles.
  - The hazard is real in count but produced no failure except possibly the seam-weld one (not traced).
- End vertices: 0 needed the ε comparison, 0 dropped, 0 non-affine rims.
  - Diagnostic run with ε also applied at joined ends (`LANE_DIV_EPS_ALL`): it finds 2 cases, both patch_memo's deliberate 1e-11 offset, and does not change the red set.
- ORIGIN MISMATCH, 104 instances: two faces holding one rim edge read different u at the same t. The division is laid from the first face's pcurve; the other face's columns use its own chart origin.
  - In: mirror_nappe_wedges (12), issue685 apex-free cone strip (4), r2_bytes (3), mirror_nappe_cones (3), r1_probe (2), no_fixture_refuses (2), issue896 (1), backref_integrity (1).
  - On those faces the columns are not at the rim's points. They still mesh, but the arm as built does not deliver "columns = the division" there. A real gap: the chart's origin is per face, and a run spans faces of different origin.

Not done:
- `repeat_columns`' #678 rule is NOT composed: a division face bypasses it, and nothing went red from that.
- The slow set; sweep beyond the pole map.

Next per your list: step 5's trace g, h, i (near-pair end vertices joined by a u-holding edge, bit-equality to the ruling's u, counts before the cut, source vs closure-made), then what the digest/byte rows hash. Step 4, the identities arm, only if you say step 3 is not clean. The seam-weld duplicate and the origin mismatch are the two candidates for "not clean".
