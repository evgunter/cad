# Review A — PR 8075, past-corner (frozen head `333e53eb0f`)

**Verdict: APPROVE-WITH-FIXES.** The widened conic floor is sound as built. My probes
found no false "clear" in 4,000 random conic/ball cases at either scalar, and
the probes can fail: halving the speed bound gives 1,718 false clears. No
verdict moves toward `Embedded` from `Crosses`. The fixes are about evidence,
not code:
- the PR's argument that M2 is safe is wrong: I built the case;
- the boolean touch gate's new behaviour is reached by no existing row;
- the census of readers in the PR and in the brief is incomplete;
- the M4 argument leaves out the presentation readers.

**What I executed.** Probes are on `embedcorner/review-past-corner-a`, in
`crates/topo/src/splitting/review_past_corner_probe.rs` (dev profile):
- `m2_a_grazing_ellipse_exhausts_the_budget_before_it_enters_the_ball`, at
  f64 and at `Interval` through `cell_region::Ball`;
- `the_conic_floor_never_clears_a_ball_a_sampled_point_enters`, a random
  sweep checked against dense sampling, at f64 and `Interval`.

Also run:
- mutants M2, M0 and a halved speed bound;
- 398 focused topo rows;
- the instrumented topo lib (3,576 rows, up to the slow set), the topo
  integration binary (1,112 rows) and the sweep binary (2,948 rows), all under
  the CI profile with an `eprintln` marker on the new path;
- 42 named sweep rows;
- two of the seven reds on current main (`4fbb5459e`);
- CI run 47053764162's kernel log, read;
- the measurement branch's gate and walk files, re-tallied.

## Claims

1. **The piece walk is a sound floor: HOLDS.**
   - `speed_range` for a conic is `Conic::speed_hi`, which is |r| for a circle
     and `larger.max(-smaller)` for an ellipse. That is the true sup of
     √(a²sin²+b²cos²), with the stored order and the sign handled.
     `bisect::reach` is ½·hi·|b−a|. The walk is depth first, a middle point
     not clear gives `Stop`, and both `Stop` and `Err` give not clear.
   - The random sweep: 4,000 cases covering circles and ellipses with axis
     ratios up to 1e4, both stored orders, generic frames, spans from 1e-2 to
     more than a full turn, 10% of them reversed. Balls are placed on the arc,
     on the conic off the arc, in the annulus, and at the ends. 2,019 cleared
     (1,094 of them only by the pieces), with **0 false** at f64 and 0 at
     `Interval`.
   - **The brief's premise is partly wrong.** `Curve3` has no parabola or
     hyperbola. An open conic is minted as a rational spline
     (`geom-brep/src/intersect/conic_arc.rs:97`), so it reads
     `ArcFloor::Ball`, which this PR leaves unchanged.
   - "A conic on a curved carrier's chart" does not arise here either. The
     floor reads the model-space `Curve3` (`injective.rs:808`,
     `carrier_touch.rs:480`), never a chart image.
2. **Cover first: HOLDS.** The cover is the conic's annulus over the arc's
   sector, a superset of the arc, so its nearest distance is a lower bound.
   The sweep counted the cover's own clears too (925 of them) and found none
   false. I found no case where the old cover-only test clears falsely.
3. **The readers' contract: HOLDS, but the census is short.** Every reader
   needs "no point of the arc in the ball", and the pieces give exactly that.
   There are more readers than three:
   - `Local::of` is called at five places in `injective.rs`: 4080, 6603,
     8204 (`reach_holds_only`), 8221 (`corner_beside`) and 8582. The last four
     certify that a presentation's reach holds only the named walls.
   - `arc_clear_of_ball` has three callers besides the gate:
     `reduce.rs:2531` and `reduce.rs:2603` (the junction end), and
     `face_reading.rs:612`, which reads on the value channel.
   - All of them carry the same contract, so all are sound. But see MINOR-2:
     **no row reaches the gate's new path.** The instrumented runs put the
     marker on `arc_clear_of_ball` returning clear where the conic's cover did
     not. It fired 0 times over topo (lib and integration) and over the
     sweep's 2,948 CI rows, the PR's new body row included. The generic marker
     fired only in the new unit row and in the new body row (4,828 times,
     through `Local` and `cell_region`).
   - The touch-gate rows that run with conic arcs, all green:
     `carrier_touch_rows::{an_ellipse_keeps_its_crossings_in_either_storage,
     an_elliptic_edge_is_not_cleared_of_a_ball_on_it_in_either_storage,
     a_crossing_within_the_band_of_the_rim_is_the_faces,
     a_span_leaving_the_rim_is_off_the_face_*}`. Not one of them reaches the
     pieces branch.
4. **Two mutants: M2 FALSIFIED (demonstrated); M4 UNSURE.**
   - **M2.** Take the ellipse a = 1, b = 0.9999 in z = 0 and the ball at
     (0, 0, 1) with radius r = d(0) − 0.9Δ, over the span [0, π/2]. Then
     d(θ) − r stays near 1e-4 over the first half (pieces must shrink to about
     2e-4 rad) and dips to −7.1e-6, 700× the escalate, at π/2. The walk
     returns `Err(Exhausted)` before it reaches the intrusion. On head the
     floor answers not clear, which is right. With M2 (`Ok(None) | Err(_)`)
     the probe goes red with "the floor clears an arc that enters the ball".
   - The PR's argument says a wrong answer "would need a stretch followed by
     an intrusion deeper than the band, which I could not build from one conic
     against one ball". One near-round conic coaxial with the ball builds it.
     The guard holds the floor up, and until now no row covered it.
   - **M4.** The PR argues only the `Near` / distance-arm reader. `Ball::clear_as`
     also feeds `Local::of` in `reach_holds_only`, `corner_beside`, `alone` and
     `beside_of`. Under M4 an edge in band of the reach ball drops out of
     `only(...)`, and a presentation would read its reach without that wall.
     I did not build a cell for it. The argument is incomplete
     (BY-INSPECTION).
5. **Nothing certifies that should not: HOLDS.**
   - The suite negatives are green: topo integration 1,112 rows, sweep's CI
     profile 2,948 rows, and the CI kernel log.
   - Re-tallied per test from the measurement files, keyed by test and not by
     line:
     - eleven: only the three named tests move (11→15, 1084→1108, and the
       move inside `reach_split_gate_window`);
     - rings: no per-test change;
     - `Crosses`: 0 before and 0 after;
     - walk: the only diff is the two projectbox split counts (1144→1110,
       2272→2255).
   - I did not re-run the TMP_GATE harness or the tour binary.
   - The body row is green on CI's slow set (31.4 s, both scalars). Under M0
     it goes red locally with exactly the PR's refusal:
     `Refused(Uncertified { 7v5, 10v1, Edge(15v1), Departure })`.
6. **Other programs' ground: HOLDS.**
   - The cone-legs assertion compares the `Ok` answers only, so a query whose
     frames all refuse passes vacuously. On CI the panic is at
     `ruled_region_rows.rs:906`, the count (30 vs 29), and not at the new
     assert. The pin is unchanged.
   - The `nextest.toml` change only adds the body row to the `ci` slow-set
     exclusion. It ran in CI's slow step.
7. **CI: HOLDS.**
   - Run 47053764162 on `333e53eb0f`: kernel red only on the cone-legs row, at
     all three eps rows; app, lint, corrupt input and the mesh meter green.
   - The seven local slow-set reds reproduce on head. Two of them,
     `face_normal::…folds_the_bit_by_hand` and
     `lift_agreement_rows::…pins_a_chart_branch`, are red on main `4fbb5459e`
     too, and are tracked (`work/ciw/a-chart-branch-guard-row-is-red-locally…`,
     `work/clear/main-red-…`).

## Findings

- **MINOR-1 (DEMONSTRATED).** The M2 argument in the PR body is false, and the
  guard (`containment.rs:1540`, `matches!(walk, Ok(None))`) had no row. My
  `m2_a_grazing_ellipse_…` probe is that row, at both scalars. The same guard
  also covers spiric and spline floors.
- **MINOR-2 (DEMONSTRATED).** The boolean touch gate's widened "clear" is
  exercised by no row in topo or sweep. The PR's sentence "CI's suite is the
  check on that" checks nothing, since nothing reaches it. The gate's
  soundness rests on the floor's unit rows alone.
- **MINOR-3 (BY-INSPECTION).** The reader census (the PR's three, the
  brief's three) leaves out the presentation reach readers of `Local::of`
  and the junction-end and value-channel readers of `arc_clear_of_ball`. The
  M4 safety argument is scoped to that short census.
- **NOTE-1.** Cost: a conic the cover does not clear now walks up to 4,096
  pieces per edge, per cell, per reader, where before it answered at once.
  Near-grazing arcs, the common case in fillets, take the full budget. No
  timing was reported. CI time looked normal (kernel 124 s).
- **NOTE-2.** The unit's title and file name still state the premise the
  trace refutes ("passes beyond its corner"). It will close under a name that
  describes something that was not the case.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5 and Q6. Q8 was partial: I read
`ArcFloor` and `ArcPieces` in full and `cell_region.rs` lines 1–80 and
200–400, not the whole file.

- `containment.rs:1474-1490`, `ArcFloor::Conic { cover, pieces }` and
  `ArcFloor::Ball { ball, pieces }`: these are now the same shape with the
  same `clears`. The variant survives only to pick a k_stats row name in
  `cell_region.rs:271-276` and `386-391`, and that 3-arm row match is itself
  written twice. Q1. *sure*
- `cell_region.rs:64-68`: the `CONIC` and `BALL` row docs ("a circular or
  elliptic edge's arc floor", "the ball holding a spiric or spline edge's
  arc") now also count piece decisions. The stats mix two readings under one
  name. *likely*
- `containment.rs:1522-1529` vs `geom/src/curves/on_carrier.rs:782-812`:
  `ArcPieces::clear` and `Curve3::clear_by` answer the same question (is a
  ball clear of a span, piece by piece) with different stop rules. The doc
  comment defends the split; a second walk is the parallel role Q1 names.
  Pre-existing. *likely*
- `carrier_touch.rs:448`: the reflowed doc line runs to about 110 columns.
  `cell_region.rs:14-15` now reads "and else piece by piece". *sure*
- `containment.rs` (the new unit row's doc): "sweeps … over radii from 1.09
  to 2", then "the ball … at radius 0.5 lies in the cover's annulus". The
  annulus meant is the conic's [0.2, 2], not the arc's radii. *likely*
- `ruled_region_rows.rs:868`: the doc says "on its five frames", but CI prints
  six classes per query. Pre-existing doc rot. *likely*
- `ruled_region_rows.rs:897-903`: with `answers` empty, `all` is vacuously
  true. That is fine as the doc states it, but the row cannot tell "every
  frame refused differently" from "agreement". Q3. *unsure*
- `work/embedchart/log.md:189`: the coupling paragraph is wedged straight
  above the next `##` heading with no blank line, inside another entry's
  section. *sure*
- The PR body argues M2 and M4 at length and both arguments turned out
  incomplete. That fits the stance's warning about long justifications.
  *sure*
