# Fork 12 — addendum 12: the schedule note (one division is feasible), and why rims agree only to a rounding

To both designers at once, the same text. Two reports from the implementer, word for word, in the order they bear on round 10. The orchestrator has checked none of it; MEASURED / TRACED / INFERRED are the implementer's own marks. Read with round 10 and fold it into that reply.

What each bears on, without reading it for you: the first is the note both of you made the gate for the one-division arm, with one condition (a rim's edge whose other side reads the span) and three costs; the arm is being built on it. The second is the trace of the rounding-near pairs: how a rim's chord parameters are made, where the last-place difference arises, and one pair whose END vertices sit an ulp apart on one ruling as different vertices, which bears on reading an end's u from the edge that holds u.

---

## 1. The schedule note

> (lattice-node-out) Step 1, the schedule note (reading only). Verdict: FEASIBLE for coordinate-line rims of analytic faces WITHOUT rewriting the chord pass. It is a post-pass over `ChordPass` (where my cut sits), or equivalently a replacement of those edges' interior parameters at the end of `compute_chords`. TRACED, with one condition and three costs.
> 
> What decides it (traced in code):
> 1. Every consumer reads only `ChordPass.params` and `.ids`. `trimmed::loop_points` evaluates the pcurve at `chords.params[&edge]` (ends from the lift's joint points); the planar lane takes `chords.ids`. `Schedule` does not leave `compute_chords`. So a rim's points can be any increasing parameter list with the two vertex ids at its ends. My cut already does this, and the ci set passes under it.
> 2. A coordinate-line rim on an analytic chart is one root at one uniform count, so nothing dyadic has to be reconciled:
>    - `rule_sides` sets `joints` to the lcm of the sides' sub-arc counts, and only an `IsoArc` side (spline chart) asks more than 1, so the root is the whole span.
>    - `Pcurve::Harmonic` is not `reads_the_span`: its speed bound is one value for the whole period, so every piece asks ⌈s·Δt/h⌉ at the same s.
>    - `schedule::partition` keeps a cut only where the halves ask STRICTLY fewer, and halves at a constant speed ask ⌈k/2⌉ + ⌈k/2⌉ ≥ k. So the partition is one piece, t = t0 + Δt·Share(i, n) (`Schedule::interior`). MEASURED on the notched pipe and the torus pair: (t − t0)/Δt = i/n to a rounding.
> 3. The sizing guarantee is per chord, and nothing reads "the count" afterwards:
>    - The rim's own count n_e satisfies its sides' steps (`FaceLattice::widths`, the lattice's own steps). So a division of the turn into N parts, with N at least every run rim's turn-equivalent count ⌈n_e·2π/span_e⌉, gives every chord at most each rim's own chord: an end piece is shorter, never longer.
>    - The lattice's column count (`AnalyticRow::axis_count` with `sizing::turn_count`'s cap) is read only to lay columns, which the arm replaces with the division's points. Their step is at most the rim's chord step, which is at most hu. So the columns are no wider than built: a finer lattice, never coarser.
>    - The triangle certificate and the correction still read every triangle.
> 
> The condition: the rim's EDGE must have no side whose image reads the span. Such an edge is a coordinate-line rim on this face but `Projected`, `Spiric` or `General` on the face across, for instance a spline face. There the partition can be several pieces at different counts, and a uniform division must be at most the smallest piece's step. That is the max of the pieces' turn-equivalent counts: an exception to read, not a rewrite. I have not counted how often it occurs (not measured).
> 
> Costs (traced):
> - `sizing::MAX_COUNT` (`ResolutionOverflow`) is checked inside `Schedule::of`. A post-pass that lays N per turn must re-check it, since N can exceed an edge's own count.
> - `short_loop_floors` and `coincident_end_floors` raise counts BEFORE the final mint. The division would override their counts on run rims. Their purpose (a floor) is kept if N is at least their counts, so N must be read after them.
> - The patch memo: earlier hacks changed chords and the memo rows stayed green. I infer, without reading the memo key, that it keys on the chord parameters or ids it is handed. Not traced.
> 
> So I am building the arm as a post-pass in `tessellate` beside the cut, as specified: N per run, end vertices' u from the u-holding edge, ε compare only where none, counted; no cut, no closure, no dedup tolerance; seam guard lifted. Next: R3 and R4 on the probe as it stands (step 2), then the arm.

## 2. The trace of the rounding-near pairs

> (lattice-node-out) Item-6 trace: why rims agree to a rounding. Probe @ tesslane/lattice-node-out-probe (LANE_NEAR_DETAIL logs each near pair; I commit it with the next push). Run: `LANE_NEAR_DETAIL=1 LANE_NO_REMOVAL=1 LANE_CUT=1 LANE_COLS=1 cargo nextest run -p mesh --test all -E 'test(a_pipe_notched_on_its_seam_meshes_at_every_delta) | test(a_rim_corner_is_the_lifts)'`. MEASURED = printed by that run; TRACED = read in code; INFERRED = marked.
> 
> A correction to my (6) first. The "unequal" counts (79/158, 79/119, 40/79) are partly my log's artifact. The near check runs while the pass is cutting, so a rim like 1v1 (79 chords before) already holds points added earlier in the same pass (158 or 119 at the moment of the check). MEASURED: rim 1v1's near point is its ORIGINAL point k = 6 of 158 = 3/79 of its arc, (t−t0)/Δt = 3.797e-2. So the honest pairs are rims of their own counts before the cut: 79 & 79 (one over π, one over π/2), 40 & 79, and the torus's 11 & 11.
> 
> a. Counts, ends, bitwise ends (MEASURED):
> - Torus (a_rim_corner_is_the_lifts, face 2v3):
>   - Edge 10v1: 11 chords, 12 points, t ∈ [−2π, 0]; pcurve u = 2π + t (Harmonic phase 2π, winding 1).
>   - Edge 3v1: 11 chords, 12 points, t ∈ [0, 2π]; u = t (phase 0).
>   - Both arcs run u 0 → 2π, and their end u are equal bitwise (0 and 6.283185307179586).
> - Pipe (notched on its seam, face 8v3):
>   - Edge 1v1: 79 chords, t ∈ [0, π], u = t, ends u 0 and π.
>   - Edge 18v1: 79 chords, t ∈ [−π/2, 0], u = −t (winding −1), ends u π/2 and 0.
>   - Edge 8v1: 40 chords, t ∈ [1.5707963267948963, π]; its start is ONE ULP BELOW π/2.
>   - So 8v1 and 18v1's ends at azimuth "π/2" are NOT equal bitwise (1.5707963267948963 vs …966). They are different vertices on one ruling (shared_ends = 0).
> 
> b. How the parameters are made (TRACED, `chords::Schedule::interior`): each piece (a, b, k) is chorded at t = a + (b − a)·Share::of(i, k), where `geom_brep::sub_arc_joint(i, k)` is `geom_core::Share::of(i, k)`, the fraction i/k. These rims are one piece each (MEASURED: (t − t0)/Δt equals i/n to a rounding), so they are uniform in t at their own count over their own span.
> - Why distinct arcs share azimuths at all (computed from the measured spans): 1v1 is 79 chords over π (steps π/79); 18v1 is 79 chords over π/2 (steps π/158). So every second 18v1 point is a 1v1 point: 18v1 at k = 73, t = −π/2 + (π/2)(73/79) = −(π/2)(6/79), u = 3π/79, which is 1v1's k = 3 of 79.
> - The torus's two rims are one span and one count, so every point pairs. It is an arithmetic coincidence of span ratio and count, not an identity the schedule keeps.
> 
> c. Where the 1e-17 to 9e-16 comes from (MEASURED values; the mechanism INFERRED from them and the pcurve forms):
> - It is NOT the same t on two pcurves: the t differ, e.g. −5.7119866 vs 0.5711987 on the torus.
> - It is two different t, each a + (b − a)·Share from a different (a, b, i, n), mapped to u by a different expression (u = 2π + t, u = t, u = −t).
> - Torus: 10v1 computes t = −2π + 2π·(1/11) = −5.711986642890533, then u = 2π + t = 0.571198664289053. 3v1 computes t = 2π·(1/11) = u = 0.5711986642890533. The fraction is bitwise the same (k/n = 9.090909090909091e-2 on both); the rounding is in a + Δt·s and in phase + t.
> - Pipe 79/79: 1v1's u = π·(39/79) = 1.5509128289873664; 18v1's u = −(−π/2 + (π/2)·Share(1, 79)) = 1.5509128289873662.
> - At the π/2 ruling, the span ends themselves differ by an ulp (8v1's t0 is not π/2 bitwise), so no recomputation from fractions could make that pair agree.
> 
> d. Is anything equal bit for bit within a pair? (MEASURED unless marked):
> - The 3-D azimuth (atan2 of the point in the surface's frame) equals each point's own u bitwise here, so it differs exactly as u does. No help.
> - The edge parameter t is different on the two edges by construction.
> - The fraction k/n is equal bitwise on the torus pair (same count, same span, same direction). It is NOT equal on the pipe pair: 39/79 on 1v1 against 1/79 from the other end on 18v1 (reversed, half the span).
> - What IS common (INFERRED, not computed in f64): the angle as an exact rational part of a turn, i/n × (span / 2π). On the pipe both are 39/158 of a turn, but only while each span is an exact rational part of a turn. 8v1's span starts an ulp off π/2, so its span is not π/2 in f64, and that pair has no exact quantity in common.
> - So a unit could compare (count, span, direction, i) where two rims share both span ends bitwise (the torus pair; 79/79 where the ends are 0/π and π/2/0 exactly). Where an end is a rounding off (the 40 & 79 pair at π/2), only a tolerance or an exact rational span decides.
