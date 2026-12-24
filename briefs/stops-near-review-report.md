STOPS NEAR REVIEW — PR 10325 at c3d069be16, against merge base 42074334802
**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wrong clear, by argument or by probe. The fixes are three sentences that are not true as written, one guard asked in the wrong order, and a record row that now pools two populations.

Probes: branch `embed/a-piece-reads-the-stops-near-it-review-26485` (9d0f2e6e24), `crates/topo/src/stops_near_probe.rs`. It holds main's test beside yours in one build, with mutants chosen by `STOPS_MUT`. Not for merge.

## Claims

1. **The ball holds the set: HELD.** `middle()` and the kept cover are of the same `RunEdge` and span. The far end is taken as an interval, so its high end is what comes off. A missing or poisoned cover gives no ball or no clear. Probed on lines, circles, ellipses, spirics, splines, periodic splines (spans up to 3 periods off the base) and points, with arcs up to a whole turn: no sampled point of a piece outside its ball.

2. **What the ball clears, the set is clear of: HELD.** Of 2,679 sets at point bounds and 21,600 at bounds 1e-12 to 1e-3 wide, none cleared with a sampled distance under reach + error.
   - *Do the two tests agree?* On the threshold, yes: both end in `stop_clear`, with the same band or the same certified error. A stop at the band is only logged on another row.
   - On the answer, no: they read the distance differently (cover and `ArcPieces` against a near run), so the ball clears some sets that a run gives up on at `NEAR_CUTS`. See MINOR 2.

3. **The early exit only gives up: HELD in probes, not proved.** `low()` is `min(least, high)`, so while one pair stands, its low end caps the run's. But `high` is replaced by the pair with the lesser HIGH end, whose low end may be greater. So "where that does not clear, no cut will" does not follow for wide enclosures.
   - I looked for a run whose low end later passed the low end of an earlier pair: 0 in about 720 runs at point bounds and 0 in about 21,400 at wide ones.
   - If one exists, a clear becomes an undecided set, and `by_feet` cuts further or hands the part to the cells. That could cost a refusal, never a wrong side. I did not reach it from a body.

4. **The first look has no more force than the exit: FALSIFIED.** See MINOR 1.

5. **The log: HELD, with a doc finding.** The clearance entry points that I read run under `k_stats::unlogged("F41")`, so the caller's frame gets neither verdicts nor escalations, and `vdiff` and `drive::classify` see nothing new. K samples do reach an installed sink. See MINOR 3. I did not trace every entry from `injective.rs`.

6. **Every caller is the better for it: FALSIFIED on time, for a straight piece against conic stops.** See MINOR 4.

7. **"No answer moves": true of the sets measured, not in general.** See MINOR 2. `clears_every_stop` is a conjunction over stops after the first look, so I compared one stop at a time. That covers a hole beside the piece, a mix of band and certified stops, and a piece longer than the face is wide. I did not build those faces as bodies.

8. **The rows can go red: HELD for the ball.** See the table, and MINOR 5 for the loop.

9. **Docs: mostly true.** Exceptions are MINOR 1 to 3 and NOTE 1.

10. **Would I have built it so?** Yes in shape. I would put the ball after a cheaper test on conics, and give `Ball::clear_of_edge` and `clear_of_stop` one body (Style 1).

## MAJOR
None.

## MINOR

**1. The first look at the vertices overrules a distance that the caller holds.** Code + claim. DEMONSTRATED at the function; not reached from a body.
`cell_region.rs`, the `held` block of `clears_every_stop`. It runs before `apart` is read and now asks `!stop_clear(middle to vertex)`, so it fails on the LOW end of that distance. Main failed only where the high end was within the reach. With a wide middle, a vertex that `apart` clears now ends the set.
- Probe `stops_probe_first_look_and_apart`: a unit segment, a vertex 1 m or 1e-6 m off its middle, coordinates ±w, `apart = d − 2w` (true of every member), reach just under it. At w = 1e-12, 1e-9 and 1e-7, main says clear and this head says not. At w = 0 both clear.
- The comment "A vertex too near the piece's middle clears by no reading" is false for `apart`.
- Direction is safe (a set left undecided). It bears on bodies at box bounds, where `StopsBy::NearRuns` passes `apart: trim_low`.

**2. "So nothing more clears either" (tracker row) and "No answer moves" (PR body) are stated wider than they hold.** Claim only. DEMONSTRATED.
More sets clear on this head, all in the sound direction. Clear here and not on main: 317 of 18,000 wide sets in one run, 71 of 3,600 in another, 1 of 2,679 at point bounds, and 6 printed by an earlier point-bound run that I stopped at its time cap. One at point bounds: a short circle arc against a spiric stop at the band, sampled distance 2.58e-3, reach 1.85e-3.
No set was clear on main and not here in these runs; the only such case is MINOR 1's.
So a refusal may become a clear on some body. Say "no answer moved on the sets compared; the ball may clear what a run's budget did not".

**3. Four K rows now hold two populations, against what their docs say.** Doc.
`cell_region_vertex_gap`, `_segment_gap`, `_conic_gap` and `_ball_gap` were a cell's. The ball about a piece now logs on them for stops at the band.
- `docs/K-REPORT.md` (CHART addendum, about :3474) says that their populations "are the sweep's cells times each face's features; they pool with nothing". No longer so.
- The `CellRegionRead` docs still say "clear of a patch's ball" and "The cell stands off a vertex".
- The audit table was updated, and is right.

**4. The ball costs more than it saves for a straight piece beside conic stops.** Code (time only). DEMONSTRATED in an unoptimised build only; I stopped the optimised build of `topo` unfinished, so take the direction and not the size.
60 stops whose runs are already started; new time over old:

| stops | segment, ball clears few or none | segment, ball clears all | arc, few or none | arc, all |
|---|---|---|---|---|
| line | 1.18 | 0.17 | 1.07 | 0.06 |
| circle | 2.56 | **1.44** | 1.17 | 0.17 |
| ellipse | 2.49 | **1.40** | 1.22 | 0.21 |
| spline | 1.28 | 0.15 | 1.06 | 0.02 |
| vertex | 1.06 | 0.11 | 1.04 | 0.05 |

For a straight piece against a circle or an ellipse, the ball loses even where it clears every stop: a conic's cover distance costs more than a run to an edge whose start is kept. The shape is a straight rest over a plane face with round holes. The PR's timings (a drum pair, two cutaways) do not isolate it. Worth one optimised measurement before the claim is made "for all its callers".
A chord whose ball grazes a near-round ellipse all along did not blow up (at most 1.8 times old).

**5. No row that I ran needs a stop's run to cut at all.** Test gap, probably older than this PR.
A mutant that gives up whenever the first low end does not clear (no cut ever) stays green over the 123 rows below. It is not a time mutant: it loses clears. The PR body names two surviving mutants, "since they cost only time". This third one costs answers, and with the ball taking the far stops, the loop is what is left to test. By reading, main has the same gap (`NEAR_CUTS`: "No row varies it"); I did not run it there.

## Mutants
Rows: `cell_region::margin_rows` and `surface_stratum_rows` (33) for all. For the survivors also `part_distance` (59), `spline_stops::rows` and `rest_rows` (31).

| mutant | result |
|---|---|
| ball without the piece's far distance | red, 6 rows |
| ball without the set's reach | red, 2 |
| ball ignoring the stop's error | red, 1 (the new row) |
| cover's near for its far | red, 6 |
| ball never asked | red, 2 (both new rows) |
| ball asked where `runs` is false | red, 1 |
| early exit out | green |
| exit back to main's form | green |
| first look out | green |
| no cut ever | green (MINOR 5) |

Is a row owed for the two time mutants? Yes, a small one, I think: the PR's gain rests partly on the exit, and a count of cuts at one stop that cannot clear would hold it, as `is_started` holds the starts.

## NOTE
1. `clears_every_stop`'s doc says the ball clears "any stop farther from the piece's middle than the piece is long". That leaves out the reach and the error. For a point piece (length 0), or a box of feet as thick as its piece, it is false.
2. The same doc says a run "starts only at a stop beside the piece". A stop with a loose cover distance starts one too.
3. The module header (:46-50) still says that the piece reading has "the set's cover in place of a ball: each stop is cleared by the piece's own distance to it". `Reach::runs` still says that a stop is read "by a near run of its own", and `Ball` is still "A cell's ball".
4. `StopsBy::PartDistance` passes `runs: false`, so it never asks the ball. That may be intended, but nothing says so.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part (I read `cell_region.rs`, `near_run.rs` and the callers, not all of `part_distance.rs`).

1. **(matters most)** `Ball::clear_of_edge`/`clear_of_point` (:499-507) and `clear_of_stop` (:888) are the same two readings, `held_arc_floor(..).clears_as(ARC_ROWS, ..)` and a norm on `VertexGap`. One pair is fixed at the band and the other takes the stop's error. The PR body says that a cell's ball, a path and a set share one test; `injective::Local::of` still uses the other pair. Class: readers of a ball against an edge; `boolean/face_reading.rs` `ball_clear_at` is a third shape. *sure*
2. **(matters)** The comment over the exit is a proof in one line ("where that does not clear, no cut will") that holds for points and not for enclosures. *likely*
3. A vertex is read against the middle twice, in `held` and again in the ball. On a point piece the ball and the run ask a vertex nearly the same question a third time. *sure*
4. `clears_every_stop` is now five tests in a closure with a `OnceCell`, early returns and a loop, then a pre-pass written after the closure and run before it. The order in which things are asked is hard to see, which is how MINOR 1 got in. *likely*
5. `NearGap`'s doc now covers three quantities: a stop's own low end, the caller's `apart`, and a distance between two points. The population means less each time. *likely*
6. The four audit rows (`predicate-dimension-audit.md` :852-855) each gained the same long clause, word for word. *sure*
7. The row says that the early exit has no row because "only the time grows". That is a measured claim (9,840 cuts to 0) with no register to retake it (Q6). *likely*

## Spec deviations
- Reported by the PR: two mutants with no row; main merged in after the checks ran.
- Not reported: sets that newly clear (MINOR 2); the first look asked ahead of `apart` with more force than on main (MINOR 1); the change of K population (MINOR 3).

## Rubric
- Idiom and structure: **4**. One test per stop, shared with the cell; held back by the second pair on `Ball` and the order of the pre-pass.
- Test quality: **4**. The new row goes red on each of the ball's three terms; nothing holds the loop.
- Doc and comment honesty: **3**. Costs and surviving mutants are disclosed, but "no answer moves", "clears by no reading" and "than the piece is long" each say more than is so.

## Executed, and only read
- **Executed**: the comparison fuzz (point and wide bounds), the exit search (5 seeds), the first-look probe, the cost and grazing probes, 10 mutants and an unmutated baseline (123 rows green, 3 ignored), `work.py lint` (ok). All at opt level 0.
- **Not finished**: an optimised build of `topo` (stopped by me); the `near_run_bodies` rows over the four surviving mutants (time cap, none red among the 6 rows each that finished).
- **Only read**: the PR's timings, its 396,751-set comparison and the rest-ask branch. No body was built to show MINOR 1 or 2. No slow set, no hosted run.
- **Wall clock**: about 47 minutes.
