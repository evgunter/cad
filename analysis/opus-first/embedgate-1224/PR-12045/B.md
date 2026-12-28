

**Verdict: APPROVE-WITH-FIXES.** I found no cell wrongly read `Outside`, no crossing body read embedded, and no verdict lost. The fixes are one false sentence on a test row and one doc sentence about the readers.

I ran at frozen head `52a7b6fbd1`. Scratch mutants were switched by an environment variable. "Main" below means the new reading switched off in the same binary; I did not build the merge base separately.

## Findings

**1. MINOR, sure, demonstrated. The random row doesn't go red without the ball, and its doc says it does.**
- `crates/topo/src/surface_stratum_rows.rs:1251` says "Red if the ball or a ruling is not asked".
- With `off_the_apex` true for every cone, `no_cell_beside_a_cones_apex_that_holds_its_face_is_placed_off_it` passed on 12 of 12 seeds at 1e-9, and on one run at 1.37e-12.
- By inspection, every face in the row has rulings ending at the apex, so the stops keep those cells and the ball is never what holds.
- It does go red without the rulings, or with the radius halved for the stops too.
- Only `a_cell_over_a_cones_apex_is_placed_nowhere` (line 1146) guards the apex ball. The PR's "all red" is true of the set of rows, not of this one.

**2. MINOR, sure, inspection. One reader of `Outside` uses it to place a station.**
- `Bracket::witness` (`crates/topo/src/clearance.rs:5885`) reads `Outside` as "this station is not on the face". It then drops the station's separation as an upper bound.
- For an `Undecided` cell the same code asks the point door, which admits `OnVertex` and `OnEdge` within the band.
- So near an apex vertex, some stations that gave an upper bound on main no longer do.
- This is sound, because the station is off the face, and the bound only becomes more honest. It could still change the kind of refusal, or the split count. I saw neither.
- "`Outside` drops a cell, and no reader takes more from it than that the face is not there" (`cell_region.rs:724`) should name this reader. So should the tracker's reader table, which lists only `Bracket::outside`.
- No reader uses `Outside` as evidence of a crossing or a touch. The walk's pair, `Bracket::outside`, `distance_to_face` and `a_point_clear_of` only drop cells. `RegionMemo::decided` only counts.

**3. NOTE, sure, inspection.** `clearance.rs:83` still says a cell within `K · ε` of the boundary is kept. Stops with a certified error have been cleared at that error since before this PR, so the sentence was already stale. It sits beside what the PR changes.

## The claims

1. **The argument holds.**
   - I moved sector faces' cones by up to 0.95 ε under their edges, so the stored vertex and rulings miss the apex.
   - Half-angles ran from 0.02 to π/2 − 0.02, in random frames, up to 990 m out per axis, with cells centred on ruling azimuths.
   - At each of 1e-9, 1e-6 and 1.37e-12 I tried 480 such faces at `f64` and 96 at `Interval`, 60 cells on each; at most 13 faces per ε did not build.
   - Between about 7,800 and 8,700 answers per ε were `Outside` within 10 ε of the apex. **None was wrong.**
   - Loops a few ε round the apex mostly can't be built. The edge certificate refused 227 to 235 of 240, and the few dozen that built had no wrong cell. My fixed grid of flat-cone rims built none, so it shows nothing.
2. **The nappe is right.** On a cone the trim's error is never under ε. A wrong nappe would therefore need a height wrong by more than ε; f64 rounding at 1 km is about 1e-13 per operation (inspection).
3. **The ball is certified.** Centre, patch box and distance are all intervals, and the test takes the low end of distance less radius. The far-off cells above agree, at 1.37e-12 too.
4. **`Outside`:** see finding 2.
5. **`Inside` to `Undecided` costs no cell.** By the code, a cell's answer differs from main only from `Undecided` to `Outside`.
6. **Bodies.**
   - 24 Boolean results through a shared apex: four cone pairs turned 0.5 to 0.9, and a box corner cut at the apex in two turns.
   - At 1e-9 and 1.37e-12, 23 read the same verdict with the reading on and off. The 20°/50° union changed from `BandGap` to `Departure`, as the PR says.
   - Two results (30°/30° aslant, `a−b` and `b−a`) read `Crosses` either way. That looks like a real pinch where the two rims meet.
   - One cone's tip pushed through another near its apex, against my closed-form oracle: 48 crossing pairs at `f64` (33 with the pierced point 0.5 to 12 ε from the apex), and 3 at `Interval`. **None was embedded**; all refused on budget. The `Interval` verdicts matched with the reading off.
   - These are open sheets that share no vertex. I have no body whose crossing starts at a shared apex vertex, and no mutant that turned one of these into a false "embedded".
7. **Mutants**, over the `topo` apex rows at 1e-9 and 1.37e-12:

| mutant | red |
|---|---|
| change taken out | 5 rows |
| ball's test dropped | 1 (the cap row) |
| `Inside` let through | 2 |
| nappe read at zero | 1 (the flat cone) |
| ruling to the apex no stop | 1 (the random row) |
| vertex no stop | 1 |
| radius halved for apex and stops | 3 |
| radius halved for the apex alone | 1 (the cap row) |
| wrong nappe | 6 |
| vertex's error zero | 1 |

   - The random row's sampling is dense enough. It counted 97 to 190 placed cells over 36 trials, against a floor of 50.
   - Its 13 × 13 grid does see a face held only near a ruling, down to its 1.1 ε exclusion.
   - The PR's `sweep` row passes at all three ε, and is red at 1e-9 with the reading off.
8. **Docs** are otherwise true: the module header, `placement_band`, `clear_of_singular`, and the audit line ("the same number, on no row").

## Ratings

- **Idiom and structure: 4.** A small change in the right place, but `off_the_apex` hand-writes an existing comparison.
- **Test quality: 4.** Every guard has a row that goes red; one row claims a guard that it lacks.
- **Honesty of docs and comments: 4.** The PR body is candid about how little is freed and what wasn't run. Findings 1 and 2 are the exceptions.

## Style

- **Q1, sure, the one that matters most.** `off_the_apex` (`cell_region.rs:735`) is `ball.clear_of_point(cone.apex(), StopError::Certified(0.0), band)` written out. `stop_clear` (line 1075) has the same certified low end of distance less reach, compared with an error. That is two homes for one comparison, and the next change to `stop_clear` would miss this one.
- **Q3, sure.** `two_cones_united_at_one_apex_are_not_refused_beside_it` asserts that all three bodies *refuse* at `Departure`. It goes red when the ellipse work makes them embed, which is an improvement. Its name promises only "not refused beside it".
- **Q3, likely.** The random row draws a fresh seed and also asserts `near > 50` (line 1312). `test_utils::fuzz`'s docs call that mix "the trap". The margin is about two to one, so I expect no flake, and the static rows already give the floor.
- **Q2, likely.** `off_the_apex` has some 30 lines of doc over six of code. The reason for the `Inside` rule is there, while the rule itself is a match guard in `cell_region_lifted`, which has no comment.
- **Q7, unsure.** `past_the_band` is a bare bool whose meaning ("may be read `Inside`") must be inferred. A three-way standing (past the band, off the apex, neither) would put both bars in one place.
- **Q4.** I swept `crates/topo`, `crates/sweep/tests` and `docs` for text that relied on "no cell in the apex band is placed". I found nothing stale but finding 3.
- **Q5, Q6.** Nothing to report. What isn't freed is tracked in the row.

Exercised: Q1 to Q7. Q8 only for `cell_region.rs`, `ruled_region.rs` and the readers.

## Not checked

- The gate's five bodies, the PR's cost table, clippy and the gate scripts. `work.py lint` is clean.
- Spline edges ending within ε of an apex, by run. I only read `rises_onto`.
- Cones held at a circle in the cell fuzz.
- The mutants at 1e-6.
- `sweep` beyond this suite's apex rows. I built it with the other suites taken out.
