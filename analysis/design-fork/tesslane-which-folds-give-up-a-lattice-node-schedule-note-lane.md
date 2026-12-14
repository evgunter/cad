(lattice-node-out) Step 1, the schedule note (reading only). Verdict: FEASIBLE for coordinate-line rims of analytic faces WITHOUT rewriting the chord pass. It is a post-pass over `ChordPass` (where my cut sits), or equivalently a replacement of those edges' interior parameters at the end of `compute_chords`. TRACED, with one condition and three costs.

What decides it (traced in code):
1. Every consumer reads only `ChordPass.params` and `.ids`. `trimmed::loop_points` evaluates the pcurve at `chords.params[&edge]` (ends from the lift's joint points); the planar lane takes `chords.ids`. `Schedule` does not leave `compute_chords`. So a rim's points can be any increasing parameter list with the two vertex ids at its ends. My cut already does this, and the ci set passes under it.
2. A coordinate-line rim on an analytic chart is one root at one uniform count, so nothing dyadic has to be reconciled:
   - `rule_sides` sets `joints` to the lcm of the sides' sub-arc counts, and only an `IsoArc` side (spline chart) asks more than 1, so the root is the whole span.
   - `Pcurve::Harmonic` is not `reads_the_span`: its speed bound is one value for the whole period, so every piece asks ⌈s·Δt/h⌉ at the same s.
   - `schedule::partition` keeps a cut only where the halves ask STRICTLY fewer, and halves at a constant speed ask ⌈k/2⌉ + ⌈k/2⌉ ≥ k. So the partition is one piece, t = t0 + Δt·Share(i, n) (`Schedule::interior`). MEASURED on the notched pipe and the torus pair: (t − t0)/Δt = i/n to a rounding.
3. The sizing guarantee is per chord, and nothing reads "the count" afterwards:
   - The rim's own count n_e satisfies its sides' steps (`FaceLattice::widths`, the lattice's own steps). So a division of the turn into N parts, with N at least every run rim's turn-equivalent count ⌈n_e·2π/span_e⌉, gives every chord at most each rim's own chord: an end piece is shorter, never longer.
   - The lattice's column count (`AnalyticRow::axis_count` with `sizing::turn_count`'s cap) is read only to lay columns, which the arm replaces with the division's points. Their step is at most the rim's chord step, which is at most hu. So the columns are no wider than built: a finer lattice, never coarser.
   - The triangle certificate and the correction still read every triangle.

The condition: the rim's EDGE must have no side whose image reads the span. Such an edge is a coordinate-line rim on this face but `Projected`, `Spiric` or `General` on the face across, for instance a spline face. There the partition can be several pieces at different counts, and a uniform division must be at most the smallest piece's step. That is the max of the pieces' turn-equivalent counts: an exception to read, not a rewrite. I have not counted how often it occurs (not measured).

Costs (traced):
- `sizing::MAX_COUNT` (`ResolutionOverflow`) is checked inside `Schedule::of`. A post-pass that lays N per turn must re-check it, since N can exceed an edge's own count.
- `short_loop_floors` and `coincident_end_floors` raise counts BEFORE the final mint. The division would override their counts on run rims. Their purpose (a floor) is kept if N is at least their counts, so N must be read after them.
- The patch memo: earlier hacks changed chords and the memo rows stayed green. I infer, without reading the memo key, that it keys on the chord parameters or ids it is handed. Not traced.

So I am building the arm as a post-pass in `tessellate` beside the cut, as specified: N per run, end vertices' u from the u-holding edge, ε compare only where none, counted; no cut, no closure, no dedup tolerance; seam guard lifted. Next: R3 and R4 on the probe as it stands (step 2), then the arm.
