(lattice-node-out) Fork 12 run, items (1), (5) and (6): the cut's logs alone, no meshing comparison. Probe @ tesslane/lattice-node-out-probe (LANE_CUT + LANE_COLS, removal off; head pushed).

Two fixes made while checking the controls, both disclosed:
- Columns are deduplicated at 1e-9·max(1, |u|), not bitwise. Bitwise dedup put two columns 4e-16 apart (two rims whose points agree to a rounding) and turned 4 of the row's cells into UnresolvedWinding at every δ.
- The cut checks near-duplicates against points added earlier in the same pass. Without that, two source rims offering one azimuth 2e-16 apart both got in, and `reach_probes::a_pipe_notched_on_its_seam_meshes_at_every_delta` went red with UnresolvedWinding at δ 2e-4.
- With both in, the ci set is 422/424, red exactly where the baseline is: the δ row, which needs the removal, and the eps-inventory row, which my scratch cfg(test) module trips.

(1) Faces with ≥ 2 rims (coordinate lines holding v) at different v. "Differ" = the rims' chord-point u sets (mod 2π, bitwise) are not equal. Counts are face meshings over the whole ci set (a body meshed at several δ counts each time):
- cylinder: 787 such meshings, 79 differ, in 5 tests.
- cone: 66, 40 differ, in 8 tests.
- torus: 127, 2 differ, in 1 test.
- sphere: 6, 0 differ. NOT REACHED.
- pole map: no face has two rims along one axis (its sphere faces are bounded by the tilted circle and pole rows). NOT REACHED.
- In total, 97 of 1,256 body meshings cut a rim, in 13 tests.
- The tests that cut: a_wide_tilted_cylinder (60 meshings), survives_near_full_wedge_pole_junction_unwrap (10), a_frustum_small_rim_joined_to_a_far_row (8), survives_mirror_nappe_wedges (4), r2_byte_stability_report (3), r1_probe_corpus_hashes (2), the notched pipe on its seam (2), mirror_nappe_cones (2), issue685 apex-free single-column cone (2), issue896 nearest admitted rim (1), backref_integrity (1), megaphone_and_silo (1), no_fixture_refuses (1).

(5) Closure.
- Passes until no rim gains a point (the last pass gains nothing): 1 pass for 1,159 meshings, 2 for 93, 3 for 4. None reaches the cap of 8. Pole map: all 48 take 1 pass, gaining nothing.
- Parameters: 4,238 points reused the other rim's edge parameter bitwise (the two pcurves give the same u at that t). 118 needed bisection. 0 rims were non-monotone.
- Rim counts before → after (chords), one line per distinct body:
  - issue896: 13, 13, 8, 11 → 30 each (3 passes).
  - r1_probe / r2_bytes: 44, 44, 25, 37 → 104 each (3 passes); 20, 20, 11, 17 → 46; 9, 9, 8, 8 → 16.
  - notched pipe: 40, 79, 40 → 79, 158, 79; and 40, 79, 79, 40 → 79, 119, 119, 79.
  - frustum to a far row: 54/61 → 114, down to 26/30 → 54.
  - wide tilted cylinder (60 δ): the two rims go e.g. 2 + 8 → 4 + 10, up to 63 + 66 → 126 + 130.
  - cone wedges/nappes: 12, 12, 15 → 24 each; 27, 27, 32 → 58; 7, 7, 8 → 14.
- No rim ends with more points than the sum of the rims it was cut against. Each rim's end count is at most the union of its coaxial run's chord points; checked on every line above, e.g. 104 ≤ 44 + 44 + 25 + 37.
- No gained point is from outside the run of coaxial faces. That holds by construction: a rim gains only the chord points of rims of a face it bounds, and closure carries them only across faces sharing a rim.

(6) Rims agreeing to a rounding but not bitwise (|Δu| < 1e-9, ≠ 0). 396 instances, all in two tests. What the hack does there: skips the point (no insertion), and the column dedup merges them.
- `reach_probes::a_pipe_notched_on_its_seam`: 380 instances, cylinder. |Δu| from 1.4e-17 to 8.9e-16. Rim pairs with counts 79/79, 18/18, 40/40, 8/8 (one count each), and also 79/119, 79/158, 18/36, 40/79, 8/16 (a count and a multiple of it).
- `a_rim_corner_is_the_lifts`: 16 instances, torus, counts 11/11.
- In every pair the two edges share NO end vertex. So no identity a unit could read: they agree by geometry, where one count (or a multiple of it) over coaxial arcs lands the same azimuths.

Items (2) to (4) (outcomes, rounds and triangles per face, against the baseline) next, from the same run.
