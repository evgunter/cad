PR 9642 fix pass: done. Head embed/placement-at-certified-error @35afdbad5f (fix 37c88afcbd, roster 35afdbad5f), pushed.
All rows below are `cell_region::margin_rows::*`; the mutant log is at the end.

1. Crossing within a band of a certified trim: `a_cell_across_the_doors_trim_is_never_decided`.
 - The top front edge is lifted 0.9ε out of the top plane; it still certifies.
 - A thin cell crosses the chord the door reads. Its centre stands 2ε out, its ball clears the lifted carrier, and the door would place it outside.
 - With the error (locus zero + 0.9ε end residual) the cell stays Undecided. Red under "clear at 0".
 - It is cell-level, not a verdict row, and here is why. Loosening step 1 can mislead only where the trim, as the door reads it, lies off the face's carrier. Step 2's band (top = the error) already masks every cell whose ball reaches the trim unless that offset exists. On today's exact fixtures the loosened mend is geometrically right, which is why the 70-ask probe read the same.
 - Under m/2 it stays green: the gap is 0.14ε < m/2. The m/2 mutant is pinned by rows 2 and 4 instead.
2. Vertex term: `a_line_trim_off_its_locus_is_read_with_its_end_residuals`.
 - The edge moved 0.4ε in-plane. Its line error and both vertices' errors read 1.4ε; a cell 1.2ε past the line is Undecided; one 3ε past it is Outside.
 - Red under "drop max_residual".
3. Pair gate: `a_locus_whose_pair_lacks_the_faces_carrier_is_read_at_the_band`.
 - The top face is re-charted, after certification, on its plane lifted 0.3ε (the unvouched swap). Every stop reads Band, and a cell 3ε out is Undecided.
 - Red under "shares_content_by always true".
 - A description off its faces' surfaces is refused at certification (DescriptionNotAdjacent), so the gate fails only when a face's carrier moves after certification.
4. m/2, behaviourally: `a_stop_is_cleared_past_its_certified_error_and_only_past_it` calls `stop_clear` directly.
 - A gap in [0.6m, 0.9m] is not cleared, nor one straddling m; one past m is; Band rows at the band.
 - Red under "clear at 0" and under "clear at m/2".
5. Step 2's band: `place` takes `(held, band)`.
 - `Held::check` reads the verdict's band. The door reads `placement_band`, `Band(m/2, m)`.
 - The reason is stated at the site: the ball step has put the centre past m from the door's trim, so no centre decision reads the zero. m/2 is a place for the zero below the top.
 - Pinned in `placement_decides_at_the_trims_certified_error_and_only_there`, which asserts `placement_band` = (ε/2, ε) on the described cube and the band on the scaffold.
6. Argument per edge kind: `StopError`'s doc (cell_region.rs).
 - A curved edge: the door reads its carrier, so the error is the locus bound.
 - A line edge: the door reads its chord (LoopEdge::Chord, on_segment). The chord lies within the larger end residual of the carrier, since the distance between two lines is affine along them. So the error is the locus bound + `max_residual`, at its upper end.
 - A vertex takes the worst over BOTH its edges in the face, each with its end residual (a line's has it already, a curved edge's adds it); `lift_boundary` pre-pass.
7. Docs:
 - The module header says both steps decide at the trim's error, and that step 2's band is `placement_band`.
 - The rows const doc says a certified stop is decided on no row (its low end against the error).
 - `Ball`'s doc names how it differs from `injective::Local::of`: that reader still clears at the band, so it keeps more features, which only widens what it asks.
 - `lift_boundary`: "reads no bracket but each edge's certified residual".
 - The README row lists tangent edges, null edges, lone vertices, moved bodies, Sym/Probe and singular-chart faces, with the knot untangled.
 - `LocusCertificate::decided_miss`: the bound is about the support; at f64 the decided distance is the rounded value.
8. One contract: `stop_clear(row, floor, ball, error, band)` subtracts the reach once. There is no closure; both callers go through it.
9. Renamed `Trim` → `StopError`.
10. `LocusCertificate::band()` is replaced by `decided_miss() -> f64`, the zero only. The caller's doc says the bound is read only where the face's carrier is in the pair by value.
11. Row filed: `work/embed/placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe.md` (P2, cost M).
 - Moved body: `EdgeCurve::carried` (geom-brep certify.rs:4243) keeps the pre-move support.
 - Sym and Probe: `same_value` is false (real.rs:416, sym.rs:5509, k_stats.rs:2904).
 - Both fall back to the band, which is the safe direction.
 For the PR body: "placement reads no trim error on a moved body, or at Sym/Probe; they stay at the band (row filed)".
12. Not done yet: the certified-error row lives on rest-of-an-edge. I am adding the line-edge caveat there now, as I merge the fixed mend in.
13. `slot_rows` removed. `two-faces-that-do-not-meet-a-slot-…` is CLOSED, with a dated "Measured" section: Embedded on main and on the mend, both pairs, ε 1e-9, slot 1.5 bands.
14. Singular charts: `placement_band` returns the band for a sphere, torus or spindle carrier, or any carrier `chart_singularity::singular_points` names (cone apex, spline collapsed side). Pinned by `a_face_with_a_chart_singularity_is_placed_at_the_band` (a cone cap holding its apex, a sphere cap over its pole); red under "singular check removed".

MUTANTS, built and red by name:
 - clear at 0: a_stop_is_cleared…, a_line_trim_off…, a_cell_across_the_doors_trim…;
 - clear at m/2: a_stop_is_cleared…, a_line_trim_off…;
 - drop max_residual: a_line_trim_off…;
 - pair gate always true: a_locus_whose_pair_lacks…;
 - singular check removed: a_face_with_a_chart_singularity….
 The tree was restored after each.

RUNS (opt 1, this box, ε 1e-9):
 - topo, ci profile: 5421/5423. The 2 reds are side_reader tilted_cap rows that fail on main.
 - sweep, ci profile: 3055/3055.
 - Slow set the diff names (share_nothing, near_run_bodies, tongue_rows, vertex_alone, revolved_notch, recourse_roster): 66/67. The roster was the red, from the renamed sites; it is fixed in 35afdbad5f and the roster plus margin rows now pass 7/7.
   The tongue far-corner rows took 717 s each; they are already in the slow set.
 - margin_rows: 7 rows at 0.008–0.03 s each.
 - Gates clean, clippy -p topo --all-features -D warnings clean, work.py lint ok.

Next: merging this into rest-of-an-edge, then item 12 there.
