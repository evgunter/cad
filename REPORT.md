# Review of PR 10798 at `0f935e0236` (reviewer a)

Probes, mutants and scripts: branch `shell/review-10798-a`, `review-10798-a/`.
"Main" below is the merge base `8bc90969ef`.

## Verdict: APPROVE-WITH-FIXES

I found no wrong verdict and no bound proved false. The one behaviour defect is
a loud one: some pairs that main answers now spend the budget (F1), and the
cause is one line in `stops`. F2 asks for rows, F3 to F6 are small.

## Findings

### F1. MINOR (fix in this PR). The walk can stop nothing when its stop size falls between ε and 10ε, and this PR puts pairs there that main answers

`curve_pair/walk.rs`, `stops` (:471). It decides `reach − floor` on the band and
stops on Negative or Zero. When the tangency floor itself lies in the band's gap
(1e-9 < floor < 1e-8 at the default band), the margin tends to `−floor` as the
piece shrinks. That escalates, so it never reads as a stop, and the piece at the
meeting is halved until the 4096 pieces are spent.

- DEMONSTRATED, sure. `case 31 1154 2` (two uneven splines that cross once): main
  answers one crossing, the head refuses `Exhausted`. Traced: floor 6.66e-9, reach
  down to 2e-17 m, 8,008 visits over the two argument orders, no stop.
  `case 31 1595 2` is the same with floor 4.2e-9.
- How often, on uneven-speed crossing pairs (`CLASS=2 walk 4000 SEED`):

  | seed | main answers | head answers | main answers, head refuses |
  |---|---|---|---|
  | 41 | 232 | 1964 | 21 |
  | 42 | 218 | 1927 | 9 |

  So the PR gains far more than it loses, but it does lose: 4 to 9% of what main
  answered in this class. Over about 8,900 pairs of nine mixed classes (seeds 31,
  32) it lost 3: the two above, and one near-tangent pair (seed 31, case 1930) that
  now escalates on `MeetRead::Window`, which this cause does not explain.
- The dead band is in main too. Main's whole-curve bend made the floor tiny, under
  ε, where `reach − floor` reads as zero and stops. Reading the bend per piece
  raises the floor into the gap.
- Evidence for the cause: a mutant that also stops once `reach` alone is within the
  band (`stop-band`) answers both cases in both orders. Over the first 2,000 of
  seed 41 it leaves 4 pairs lost to main where the head loses 10, and `Exhausted`
  falls from 1007 to 958. I did not find the cause of the 4.
- The PR body's "No answer became a wrong or a missing one" is about the suites it
  ran, and I do not dispute it there. No row holds this case.

### F2. MINOR. Most of the walk's own changes have no row that goes red

DEMONSTRATED, sure. Each mutant ran against the 495 `curve_pair` rows that I ran
(fuzz included), or the 16 `section_bounds` rows. These left every one of
them green:

- `floor-whole`: the stop size read off the whole carrier's bend. That is the change
  `floor`'s doc argues for, and `spans_of_uneven_speed_beside_each_other_read_clear`
  says it is red "where a piece is cut to a size the whole carrier's bend sets".
  It is not red for this mutant. It is red for `accel-whole` and `order-turn`.
- `kappa-whole`: the run's `|C″|` over the whole curve's floor, as main had it. The
  body's new gain (a crossing proved at `g = 0.02`) is therefore held by no row in
  geom-brep: the three rows that showed it moved to `0.01`, where both readers
  agree (geom's `a_stretch_is_read…` does catch the bound itself). One line that asks for the crossing at `0.02` would hold it.
- `window-piece`: `window` meters the way to the polished point by the piece's speed
  and not by the piece run out to that point (`Piece::out_to`, new here). This is
  the one new place in the walk where a slip is unsound, and nothing sees it.
  `window-tenth` (a window ten times too short) is green too. My own search got no
  wrong verdict from either (1,200 mixed and 1,500 near-tangent pairs), so it may
  take a constructed pair.
- `settle-any` and `settle-tenth`: the settling rule. Every floor stays true, but
  with `settle-any` the loosest falls from 0.446 to 0.005 of the truth (tube 3000 1).
- `answer-spent`: `tube_bounds` answers on a spent budget. The touch row takes the
  other exit (the middle states no floor), so the `Exhausted` arm is unread. The
  mutant of the other exit is caught, as the body says.

### F3. MINOR. `curvature_hi_over` answers NaN on a straight run where its own piece states zero

`NurbsCurve3::curvature_upper_bound` (nurbs.rs:2486). DEMONSTRATED, sure
(`bin/still`): degree 1, x = 0, 1, 1, 2 on knots 0..3, run (0.2, 0.8): speed floor
1.0, `|C″|` 0.0, curvature NaN, and poison at `Interval`. The piece says 0, but
`bound.min(over(whole))` is `0/0` when the whole curve has a still leg and `min`
passes NaN on. It is conservative, and main says NaN too. It contradicts the
new doc ("Never more than the quotient of the run's own two bounds", here 0) and the
PR's point, since a slow place elsewhere takes the bound away.

### F4. NOTE. A join meters a spline's foot at a floor that may not cover the foot

`topo/src/boolean/join.rs`, `FootSpeed::of`/`between` (:2057, :2070).
BY-INSPECTION, unsure. For a spline `between(a, b)` returns the floor over the
component's span, whatever `a` and `b` are. On main that was the whole carrier's
floor and so held for any foot. Now it holds only inside the span, and I found no
guard that keeps a spline's partner foot there. If a foot can lie past the span on a
slower stretch, the travel is overstated. I built no such join.

### F5. NOTE. Text that the change left behind

BY-INSPECTION, sure of the text.
- `topo/src/census/curved.rs:139-142`: "every other kind's whole-carrier floor".
- `topo/src/boolean/join.rs:2023-2040`: `FootCarrier`'s doc says that a line, a
  circle and an ellipse are the carriers whose window floor reads the window. A
  clamped spline's does now too, and is still handed its span's.
- `section_bounds.rs:853`: "a span here is cut whole into its pieces, … one split per
  piece". Pieces are now halved.
- The tracker row's closing note says a clear pair does not refuse "at any other
  drawn". Twelve more seeds here agree (F7), and draws cannot prove it.

### F6. NOTE. Refusals cost more in one class

DEMONSTRATED. Uneven-speed tangent pairs, which mostly spend the budget on main too:
median 4.3 times main's time, 90th percentile 39, worst 142 (summed 5.9 s to 18.4 s
over seeds 31 and 32). Of pairs that both answer, one more than doubled by over a
millisecond (2.4 to 7.8 ms).

### F7. NOTE. The fuzz row now asks for zero refusals

`one_spline_fuzz.rs`, `refused == 0`. Seeds 101 to 112 pass, with 41 clear pairs in
all. Given F1, a rare draw could turn it red on an unrelated PR. Unsure.

## The claims

1. **Bounds are true over a run: held.** `bounds`, about 54,600 random runs (degree 1
   to 5, repeated knots, negated knots, weights to 1e±3, runs on a knot, ulps off,
   outside, reversed, zero width): no violation at `Interval`, points or wide
   parameters, sampled in enclosures. At `f64`, 7 `sup` readings lie up to 5.9e-8
   relative under the sampled speed at weights of 1e±3, the disclosed rounding
   posture. The dual's values equal `f64`'s bit for bit. Tightness: least speed over
   floor has median 1.1, 90th percentile 130. Curvature is loose on random nets
   (median over 1e3) but far under the whole curve's. The bisection is sound, since
   held knots ascend in disjoint brackets (inspection). A closed spline reads the
   whole loop (inspection; not run). Symbolic: not settled.
2. **No floor, no curvature bound: held**, by inspection of the readers, with
   `bounds` and `still`. F3 is the converse, a bound lost.
3. **The walk misses nothing: held.** `walk` against my own dense search and polish,
   8,000 pairs in mixed, near-tangent, tangent, uneven and beside classes: 0 lost,
   0 invented, 0 miscounted. "Clear" subtracts bounds over the whole of both pieces.
   Uniqueness is proved in a window whose bounds cover it (`out_to`,
   `curvature_near`), and not on the piece's own bend.
4. **The walk ends in budget and loses no answer of main's: ends, but loses some**
   (F1).
5. **`tube_bounds` states a true floor: held.** `tube 3000 1`: 1,866 floors stated,
   none over the truth, loosest 0.446 of it (main 0.114). The head states 55 poses
   that main refuses, and refuses none that main states. The cover argument in the
   doc is right: halves part the piece, and only settled pieces are dropped. The
   brief's pairs of cones or of tori never reach this: they refuse
   `Unstated::Pair`.
6. **Plane against generators: held**, by the same runs and by hand. With the normal
   at φ to the axis and half-angle α, `|cos θ| ≤ sin(φ + α)`, so
   `sin θ ≥ |cos(φ + α)|`, on both nappes, and zero for a plane parallel to a
   generator.
7. **Changed answers and moved rows: held in part.** With the three rows put back to
   0.02 all three fail on the head and pass under `kappa-whole`, so the stated reason
   is right. At 0.01 they still test their names. `many_feet…` goes red when a foot
   does not hold its cells (`cells-unheld`). I did not reproduce the three changed
   walks of the suites.
8. **Other readers: held**, by inspection of the callers in geom-brep and topo, but
   for F4 and F5. `param_reach` stays on the whole curve's floor and is sound.
9. **Cost: held** but for F6. Median head over main by class: planar 0.84, through
   0.73, near-tangent 0.48, tangent 0.26, beside 0.75, uneven crossing 1.01,
   hyperbola 6.65 (a few ms). A tube reading is 0.7 ms at worst (main 0.2).
10. **Rows go red: fell in part** (F2).

    | mutant | caught by |
    |---|---|
    | first span of a run dropped | `a_stretch_is_read…`, `a_closed_splines_point…`, `a_crease_costs_only…` (geom); no row of geom-brep |
    | last span dropped | the first two; 3 `one_spline_rows`, `a_far_foot_keeps_its_place…`, the fuzz row (a lost crossing) |
    | bend read on the neighbour | `a_stretch_is_read…`, 2 `walk::tests::a_held_window…` |
    | run's least speed as greatest, or whole-curve speeds | `a_stretch_is_read…` |
    | halve the shorter first | 19 walk rows |
    | halve in turn; whole `\|C″\|` | `spans_of_uneven_speed…` |
    | floor at the middle taken | 8 of 16 tube rows |
    | half a piece lost | `equal_cylinders…` |
    | generator floor off / wrong sign | 2 rows each |
    | point walk on the whole curve's speed | none run; cost only |
    | those of F2 | none in geom-brep |

## Deviations from the PR's text and the tracker

- Reported, and true: the 0.02 to 0.01 move, the timings taken before the bisection,
  the fuzz allowance removed.
- Silent: F1's lost answers, and that the per-piece stop size has no row. The closed
  row's text describes the change rightly.

## Rubric

- Idiom and structure: 4. One table and one bisection serve speed, bend and walk; F1's
  stop rule is old.
- Test quality: 3. The bounds and the tube are well held; the walk's changes are not
  (F2).
- Doc and comment honesty: 4. The proofs are right and limits are disclosed; F2's
  first item, F3 and F5 are off.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The two that matter most are marked *.

- * **Q1, likely.** "Greatest bound over the spans a run meets" is written three times:
  `speed_upper_bound_over` (nurbs.rs:2462), `Read::hi_over` over its own `speeds` list
  (walk.rs:218), and `point_walk` over another (on_carrier.rs:849). The new shared
  part is only the search, `spans_met`. The class is a caller that keeps its own
  per-span table next to the one the curve holds.
- * **Q3 and Q5, sure.** F2: a row's doc names a mutation that leaves it green, and
  rows were moved off the one input that showed the improvement.
- **Q2, likely.** `spans_met` is now public in `geom`, and asks in prose for spans and
  a run that ascend. Nothing checks either; a list out of order gives a wrong slice in
  silence.
- **Q2, unsure.** `Span::floors` (section_bounds.rs:680-712) has about as much
  argument as code, twice in the same terms as the PR body.
- **Q4, sure.** F5's comments.
- **Q7, unsure.** `stops` takes an optional floor and has two rules inside it, and the
  gap of F1 sits between them. `length_upper_bound` still scans every span with
  `proved_below` where its neighbours now bisect.
- **Q1, unsure.** `halves` is a new free function in section_bounds.rs:759, beside a
  dozen others of that name in the crate, some on rows of points (`one_net.rs:419`).
- Nit, sure: `curvature_hi_over`'s doc has an unwrapped line, and `curvature_hi`'s a
  broken one (carrier_speed.rs:307-330).

## What I ran, and did not

Ran: the four probes on head and main (release); 24 mutants, chosen at run time, over
the geom speed, curvature and foot rows, `curve_pair` and `section_bounds` (dev
profile); the baselines without a mutant, all green for the rows used; fuzz seeds 101
to 112. The full geom lib suite timed out at 40 s with every row shown passing, and I
ran it no further.

Not run: topo and sweep; the workspace gates; other ε; a closed spline over its wrap,
or a symbolic scalar, in my own probes; F4 as a body; the PR's suite comparison and
its timings. `accel-whole`, `order-turn`, `order-shorter` and `inf-whole` ran
on 72 of the walk rows only, and `stop-band` in my probes only.

Isolation: I opened no other review's branch, log or transcript.

Start 2026-12-24 19:34:44 UTC. End 2026-12-24 20:17:44 UTC. Token totals from my transcript,
each message id once, up to the writing of this report: input 102, output 71142, cache
write 412510, cache read 11296261.
