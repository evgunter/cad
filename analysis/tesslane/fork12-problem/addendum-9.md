# Fork 12 — addendum 9: the count, first part (where the cut acts, its closure, and rims that agree to a rounding)

Two messages from the implementer, word for word; the orchestrator has run none of it. The first (21:12Z) is its plan for the run, with a warning about the columns change on the other arms without guards. The second (21:29Z) is items (1), (5) and (6) of the count: no meshing comparison yet. Outcomes, rounds and triangles per face against the baseline are still to come.

## The plan, and the warning (21:12Z)

> (lattice-node-out) Fork 12 run: the plan, before building.
> 
> A warning first: my quick M-h (columns = rim points, on every analytic arm, no guards) turned 42 of 424 ci rows red, with removal on and off alike. They are mostly ball/pole and digest rows: pole fans, the one-face ball, placed balls, a cone through its apex, the funnel, plus every byte or digest pin. So the general version needs the guards below, and I will report what each guard leaves out.
> 
> (i) Columns. On every analytic lattice face (torus, cylinder, cone, sphere; the walked cylinder/cone faces take no lattice and are untouched):
> - The face's rim points are its polygon points on a lifted row whose pcurve is a coordinate line holding v (`straight_row` == Some(false)), excluding singular points (a pole, an apex).
> - The columns are those points' u, strictly inside (u0, u1), deduplicated bitwise. They are continued at the face's own column step hu = (u1 − u0)/nu past the outermost rim point toward u0 and toward u1, stopping half a step short of the window's end.
> - A face with no such rim point keeps its lattice as built.
> - Cannot reach: a rim that is not a coordinate line (a tilted or spiric section is not a rim here); a spline face; and I leave `repeat_columns`' #678 guard as it is: a face whose polygon holds one id at two u keeps its original columns, and I count those faces.
> 
> (ii) The cut, in `tessellate` right after `compute_chords`, where the band is known. For each analytic face, take its lift's rim rows (coordinate lines holding v). For each pair of its rims whose v differ, read the chord points' chart u (the pcurve at the chord parameters, as the polygon reads them) and insert into each rim the other rims' u. The edge parameter t is found by bisection on the rim's monotone u(t); for a periodic chart, u is matched modulo the period.
> - "Reuse the other rim's parameter exactly": two edges have different parameters in general. Where two rims' pcurves give the same u at the same t (one parameterisation), I reuse t bitwise; otherwise I bisect, and I count which.
> - Never add where the rim already has that parameter (bitwise) or a vertex at that u (bitwise).
> - New points are minted on the edge's carrier and go into `ChordPass`, so both faces of the edge read them. Repeat over all faces until no rim gains a point, capped at 8 passes.
> - Cannot reach: rims of a spline chart; a rim whose u(t) is not monotone (I check, and skip and count).
> - On (6): I will report pairs equal to 1e-9 but not bitwise, and whether they share end vertices and a schedule count.
> 
> Time: about an hour to build both and check them on the controls, then about 30 minutes of runs (ci set and pole map with removal off, plus the controls). I will send (1), (5) and (6) first, as soon as the cut runs, since they need no meshing comparison. Each hack is committed to the probe branch as it lands.

## Items (1), (5) and (6) (21:29Z)

> (lattice-node-out) Fork 12 run, items (1), (5) and (6): the cut's logs alone, no meshing comparison. Probe @ tesslane/lattice-node-out-probe (LANE_CUT + LANE_COLS, removal off; head pushed).
> 
> Two fixes made while checking the controls, both disclosed:
> - Columns are deduplicated at 1e-9·max(1, |u|), not bitwise. Bitwise dedup put two columns 4e-16 apart (two rims whose points agree to a rounding) and turned 4 of the row's cells into UnresolvedWinding at every δ.
> - The cut checks near-duplicates against points added earlier in the same pass. Without that, two source rims offering one azimuth 2e-16 apart both got in, and `reach_probes::a_pipe_notched_on_its_seam_meshes_at_every_delta` went red with UnresolvedWinding at δ 2e-4.
> - With both in, the ci set is 422/424, red exactly where the baseline is: the δ row, which needs the removal, and the eps-inventory row, which my scratch cfg(test) module trips.
> 
> (1) Faces with ≥ 2 rims (coordinate lines holding v) at different v. "Differ" = the rims' chord-point u sets (mod 2π, bitwise) are not equal. Counts are face meshings over the whole ci set (a body meshed at several δ counts each time):
> - cylinder: 787 such meshings, 79 differ, in 5 tests.
> - cone: 66, 40 differ, in 8 tests.
> - torus: 127, 2 differ, in 1 test.
> - sphere: 6, 0 differ. NOT REACHED.
> - pole map: no face has two rims along one axis (its sphere faces are bounded by the tilted circle and pole rows). NOT REACHED.
> - In total, 97 of 1,256 body meshings cut a rim, in 13 tests.
> - The tests that cut: a_wide_tilted_cylinder (60 meshings), survives_near_full_wedge_pole_junction_unwrap (10), a_frustum_small_rim_joined_to_a_far_row (8), survives_mirror_nappe_wedges (4), r2_byte_stability_report (3), r1_probe_corpus_hashes (2), the notched pipe on its seam (2), mirror_nappe_cones (2), issue685 apex-free single-column cone (2), issue896 nearest admitted rim (1), backref_integrity (1), megaphone_and_silo (1), no_fixture_refuses (1).
> 
> (5) Closure.
> - Passes until no rim gains a point (the last pass gains nothing): 1 pass for 1,159 meshings, 2 for 93, 3 for 4. None reaches the cap of 8. Pole map: all 48 take 1 pass, gaining nothing.
> - Parameters: 4,238 points reused the other rim's edge parameter bitwise (the two pcurves give the same u at that t). 118 needed bisection. 0 rims were non-monotone.
> - Rim counts before → after (chords), one line per distinct body:
>   - issue896: 13, 13, 8, 11 → 30 each (3 passes).
>   - r1_probe / r2_bytes: 44, 44, 25, 37 → 104 each (3 passes); 20, 20, 11, 17 → 46; 9, 9, 8, 8 → 16.
>   - notched pipe: 40, 79, 40 → 79, 158, 79; and 40, 79, 79, 40 → 79, 119, 119, 79.
>   - frustum to a far row: 54/61 → 114, down to 26/30 → 54.
>   - wide tilted cylinder (60 δ): the two rims go e.g. 2 + 8 → 4 + 10, up to 63 + 66 → 126 + 130.
>   - cone wedges/nappes: 12, 12, 15 → 24 each; 27, 27, 32 → 58; 7, 7, 8 → 14.
> - No rim ends with more points than the sum of the rims it was cut against. Each rim's end count is at most the union of its coaxial run's chord points; checked on every line above, e.g. 104 ≤ 44 + 44 + 25 + 37.
> - No gained point is from outside the run of coaxial faces. That holds by construction: a rim gains only the chord points of rims of a face it bounds, and closure carries them only across faces sharing a rim.
> 
> (6) Rims agreeing to a rounding but not bitwise (|Δu| < 1e-9, ≠ 0). 396 instances, all in two tests. What the hack does there: skips the point (no insertion), and the column dedup merges them.
> - `reach_probes::a_pipe_notched_on_its_seam`: 380 instances, cylinder. |Δu| from 1.4e-17 to 8.9e-16. Rim pairs with counts 79/79, 18/18, 40/40, 8/8 (one count each), and also 79/119, 79/158, 18/36, 40/79, 8/16 (a count and a multiple of it).
> - `a_rim_corner_is_the_lifts`: 16 instances, torus, counts 11/11.
> - In every pair the two edges share NO end vertex. So no identity a unit could read: they agree by geometry, where one count (or a multiple of it) over coaxial arcs lands the same azimuths.
> 
> Items (2) to (4) (outcomes, rounds and triangles per face, against the baseline) next, from the same run.

## What is asked (round 8; the same questions to both designers)

Your two round 7 rules for reading the count agree except in one place, and the count has landed on it. Item (6): 396 pairs of rim points agree to a rounding and not bit for bit, in two tests, and by the implementer's account in none of them do the two edges share an end vertex: they agree by geometry, where one count (or a multiple of it) over coaxial arcs lands the same azimuths. One of you wrote that such a pair with no identity to read withdraws the cut ("the cut would need a tolerance, and I would not ask Ev for one"); the other wrote that the text stands and the unit owes a rule before landing. And the probe needed two tolerances to get through its controls: columns deduplicated at 1e-9·max(1, |u|), and near-duplicates checked within a pass; without them, faces that mesh today come back `UnresolvedWinding`.

1. Is there an identity here that the code could read with no tolerance? Say exactly what it is and where it lives (for example: two coaxial arcs chorded on one schedule from points that are one value by construction, so that chord point k of n on one rim and chord point jk of jn on another are the same fraction of the same turn; or the chord points' chart coordinate made one value at the source, so that agreeing rims agree bit for bit). Say which of the implementer's pairs it covers (79/79, 79/158, 79/119, 40/79, 18/36, 8/16; 11/11 on the torus) and which it does not. The implementer calls 79/119 and 40/79 "a count and a multiple of it"; the orchestrator cannot see that from the figures as given (they may count points on one side and chords on the other), and has not traced it. If you need a fact about how those rims come to be chorded as they are, name it and the orchestrator will have it traced.
2. If there is none: does the cut go to Ev with a tolerance in it, with something else in its place (for instance, the rims of a run of coaxial faces chorded from one division in the first place, so that there is nothing to cut and nothing to compare), or not at all? Compare the final states.
3. What you read from (1) and (5) against your own round 7 rule: where the cut acts (cylinder 79 of 787 face meshings, cone 40 of 66, torus 2 of 127; sphere and the pole map not reached), the closure (at most 3 passes; no rim past the union of its run), and rims that double or more (13 → 30, 44 → 104, 40 → 79).
4. The warning in the plan: with no guards, columns laid through rim points on every arm turned 42 of 424 ci rows red, most at poles and apexes or on digest pins; with the guards the implementer describes, 422 of 424, red where the baseline is. Does a rule that needs those guards (no singular point as a rim point; a face whose polygon holds one id at two u keeps its own columns; a rim that is not a coordinate line is not a rim) still read as the one sentence you both signed, or does the sentence owe those words?
5. Whether your answer on the removal's strike depends on any of this.

Answer to the orchestrator as before, at most 100 lines. Do not rewrite `For Ev` yet: items (2) to (4) of the count are still to come.
