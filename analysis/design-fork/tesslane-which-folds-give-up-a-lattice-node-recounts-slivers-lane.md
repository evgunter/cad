The two re-counts, then the slivers. Final configuration: run-wide division, end lines on every face of the run, LANE_CLEAR_DIV, SPINDLE and FLOORRUN on, removal off; mesh ci set, log cut-ci-cd.log from the 1(c) run.

(a) Rims with a piece shorter than 1/16 of the division's step: 63 of 1,993. The shortest is 1.592e-11 of a step.
- How counted: one DIV2RIM line per rim per tessellate call. A test that meshes the same body several times counts each call, so 1,993 is rim-calls, not distinct rims. The piece is measured after the arm lays the rim, in u, against the run's step 2π/n.
- Distinct rims by (test, label, face, edge): 10 short of 368. Many tests set no label, so repeat calls within a test fold together there; this distinct count is a lower bound.
- These are the same figures as the earlier probe. That is expected rather than a coincidence: LANE_CLEAR_DIV changes only the lattice clearance box and never touches the chords, and SPINDLE and FLOORRUN change only the near-axis body, which has no short piece. Measured: the counts are equal.

(b) Points laid once because the fold read could not tell them apart: 21.
- How counted: the sum of DIV2BODY laid_once over every tessellate call. These are rim points within `cert::rounding_allowance(coordinate_scale)` in space of the point laid before them on the same rim.
- Where: r1_probe_corpus_hashes 1+6, r2_byte_stability_report 1+6, survives_backref_integrity 2, survives_chordal_hunt_mirror_nappe_cones 2+3. The r1 and r2 pairs are the same body in two tests.
- Separately: 103 division points not laid because the rim's own end served within the allowance (end_served).
- Unchanged from the earlier probe, for the same reason as (a).

Row noted for the unit's list: the window end one ulp from a division column (u0 = −315.00000000000006 against −315), which is laid as its own column today and collapses the clearance box. It goes under "laid once".

THE SLIVERS. One-rim cell r 0.1, LANE_YLO −2. The section end is placed off the 45° division point by g = 2e-15, 1e-14 and 1e-13 m on either side (c = cos(π/4 ∓ g)); δ 1e9 and 1. Run with and without LANE_CLEAR_DIV: the bytes are identical, so the clearance does not touch these cells. All 12 runs mesh with check_mesh ok and take no round. Probe 09e5497ae9, LANE_DOTS.

The corner dot: for each triangle, the least over its corners of (resolved normal · outward unit normal) / validate::normal_bound(tri). The fold read calls a triangle folded at ≤ 1. Reported per cell, the least over the mesh:
- g = 2e-15, both sides: no sliver. The end line and the division column merged at column level (cols_merged 12, within tol_u = allowance/ρ), and no triangle on the mesh has a side under 1e-12 m. Not measured: the realised gap after c rounds to f64 (about 13 ulps); it is inferred to be at or under the allowance, because the columns merged.
- g = 1e-14, end inside the division (c 0.7071067811865546): a rim piece of 1.244e-14 steps (DIV2RIM). Least dot/bound = 3.457, on 8v1: B26 (−315°, −90°), B0 (−315°, −90°) and B19 (−311.33°, −45°). B26 is the rim's division point and B0 the rim's end vertex, 9.73e-15 m apart; bound 1.93e-16. Lattice slivers too: on 5v1, two nodes on the columns −45 and −45+ε (the division line and the end line), 8.79e-15 m apart; their triangle reads dot/bound 4.907.
- g = 1e-14, end past the division (c 0.7071067811865405): no rim piece (the division point falls outside the rim span). Least dot/bound 4.713 on 5v1: two nodes 9.11e-15 m apart on −45 / −45+ε and the vertex B3 (−45°, 90°). The node pair at v 180 reads 4.907.
- g = 1e-13, inside: least 35.46 on the same 8v1 shape, a side of 9.99e-14 m. The node pair on 5v1 reads 50.38 (side 9.03e-14).
- g = 1e-13, past: least 48.27 on 5v1 (side 9.33e-14). The node pair reads 50.38.

So the window between laid once and resolved is narrow. At 1e-14 m (about 5.5 times the allowance) the worst corner is only 3.46 times the rounding bound. The dot scales with the sliver, about ×10 per ×10 in g, so a gap of about 3e-15 m would put a corner near 1 × bound. That is inferred from the scaling and not run. The slivers arise twice: on the rim (division point against the end vertex) and in the lattice (division column against the end-line column, not merged because they are wider apart than tol_u). The second needs no rim piece at all.

Next, unless you redirect: g = 2.5e-15 / 3e-15 / 5e-15 to find where the dot crosses 1, or anything else you send.
