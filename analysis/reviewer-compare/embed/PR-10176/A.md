REST BESIDE A SPLINE REVIEW

PR 10176 at the frozen head 3db7cf562b. Probes: (branch withheld).

**Verdict: APPROVE-WITH-FIXES.** The hull gap is sound: I found no wrong Clear anywhere. The cut rule (`cut_of` / `bend_in_the_way`) is the problem. It turns readings that main decides into undecided ones. I ask for M1 to be fixed before merge. I found no ordinary body that meets it, so by the brief's bar it is not a MAJOR.

**How "parent" and "main" are read below.** One binary has switches:
- [0]: this head.
- [100]: no hull reading, so the reading is PR 10051's.
- [101]: also without the reading along the normal, so boxes alone, as I take main to read. I did not build main itself.
- [10]: the hull reading on, no bend cut.

## MAJOR
None.

## MINOR

**M1. The bend cut spends the budget on a bend that costs the gap nothing. Readings that main and the parent decide become undecided. DEMONSTRATED. Class: code. Falsifies claims 6 and 8, and part of 5.**
- `part_distance.rs:1470-1508` cuts the greatest of three bends, whatever direction each bends in. An arc whose plane lies along the face bends across the gap direction, so that bend takes nothing from the gap. The rule still halves the arc until its bend is under a quarter of what the gap lacks, and the cell, which is what blocks, is never cut.
- Fixture: the unit square twisted as z = c(x−½)(y−½), a quarter arc of radius r in its tangent plane, `f64`, ε 1e-9, at rest. Cells show the verdict and its cuts:

| c, distance, r | [0] head | [100] parent | [101] boxes | [10] no bend cut |
|---|---|---|---|---|
| 1e-6, 1.1 bands, 0.4 | undecided, 4096 | clear, 38 | clear, 44 | clear, 5 |
| 1e-6, 3 bands, 0.4 | at band, 1539 | clear, 15 | clear, 24 | clear, 2 |
| 1e-6, 10 bands, 0.4 | undecided, 4096 | clear, 7 | clear, 12 | clear, 2 |
| 1e-5, 100 bands, 0.4 | clear, 1800 | clear, 6 | clear, 11 | clear, 2 |

- **It reaches further at ε 1e-12**: at c = 1e-6 it is lost out to 1000 bands. At ε 1e-6 nothing in the grid was lost, only made dearer (954 cuts against 18).
- **Turned**, [100] and [101] are undecided on these too, and [10] clears them in 2 to 5 cuts. So the hull reading alone would be a clear gain here, and the cut rule hides it.
- **Rest-shaped arcs** (begun 1.1 bands from a corner, 200 shapes): 2 lost at 1e-9, both lying in the face's plane over a twist of 1e-6 or 1e-5; 4 lost at 1e-12. No arc that left at a slope of 1e-3 or more was lost.
- **The stall is reached without one paying cut**: at 1e-12 four of those stop `AtBand` after 256 to 273 cuts, 256 of them idle, where [100] reads `InBand` in 42 to 114.
- **Random shapes**: head against [100], 1 lost in 865 (seed 2, case 11), 8 gained. Head against [10], 1400 shapes: 29.0k cuts against 18.3k, 120 dearer by more than 8 cuts, the worst listed all arcs, up to about 150 times.
- **The rule does earn its place** on a ruling beside a cylinder, where without it the 11 ε rows fail. The fault is only that it does not ask which way the bend points.
- **What asks it**: main's part ask today, for a part this near a nearly flat spline face. The unwired rest ask starts every rest about 1.1 bands off, so it will meet the near range more often.

**M2. `STALL_CUTS`'s table and three comments are stale on this head. DEMONSTRATED. Class: doc.**
- `:2514` says 232 idle cuts for the spline-wall arc at seven bands. The head reads 18 (at −7) and 41 (at +7); with the hull off, 232 and 160.
- `:2517` says 46 for the coil springs. On the tour walk the `spring` body now reads at most 9 idle and at most 58 cuts in any clearing reading. That is a different door from the gate tests the row names.
- "The margin is thin" and "a part a little longer over its gap stalls" rest on these. At 3e6 and 1e7 ε across, seven bands off, the head now clears where the parent stalls.
- `:1396` ("240 cuts idle in place of 232") is stale for the same reason.
- `:232` (`Pair::low`) and `:2536` (`BELOW_ZERO_SHARE`) say a low below zero comes only from the reading along the normal. The hull gap gives one too.

**M3. Two tracker rows are moved and not touched. Class: doc.**
- `a-longer-coil-may-run-a-parts-reading-out-of-its-cuts` (3,392 of 4,096 cuts): probably no longer so, by the 58 above. Its three tests need measuring again; I did not run them.
- `an-undecided-cells-station-taken-as-on-the-face-has-no-row-that-reads-it`: this PR's rows supply what it owes. Taking the station without the door turns `a_part_on_the_carrier_past_an_inner_trim_clears` and `a_part_beside_a_folded_spline_…` red. It can close.

**M4. The gap row claims a red it does not have, and no row sees rounding. DEMONSTRATED. Class: test gap.**
- `spline_rows.rs:529` says the row goes red where the direction's length is not divided out. It stays green under that mutant, since the hulls are under a metre apart and the error makes the gap smaller. Three other rows catch it, by reading too little.
- `:614` allows 1e-12, about 1,000 times the rounding at this size. My mutant that takes 4e-16 relative back off each support survives all six rows. The PR body lists "its rounding dropped" as red and gives no definition, so I could not re-run the author's own.

## NOTE
- **N1. A refusal at the budget costs more**: for the quarter-wall arc at 1.5 bands, 3e6 ε across, 3.8 s at the budget against 0.6 s at the stall. It only matters where a reading fails.
- **N2. No hosted test run on this head**: its only check run is `merge ref`. The PR's local runs are the gate, and I did not repeat them.
- **N3. All six new rows are in the slow set**, so a later PR that edits `part_distance.rs` alone does not run them.

## Claims
1. **Hulls hold their content: held.** 65,300 random cases checked at `Interval`: degree 1 to 3, interior knots of any multiplicity, weights to 1e±8, collapsed sides, cells over knots and down to 1e-9 wide; line, circle, ellipse, spiric, periodic and rational pieces; some 1e4 from the origin. None short. Rounding is in the bound, since both supports are read at `Interval`. All coefficients were exact points; wide ones were not tried.
2. **Any direction is from below: held.** Random directions, scaled from 1e-160 to 1e150, never read past the sampled distance. Zero, NaN, infinite, subnormal and 1e300 directions gave no certified gap.
3. **The direction is only a choice: held**, by inspection. The search reaches a verdict only through `support_gap`.
4. **The cell's trim: held**, by inspection and by the rows. Reading the gap before placement only keeps a cell that is already past the band.
5. **Any cut is sound: held** for cover and for termination. The stall count's meaning is not kept (M1).
6. **The cut rule helps and costs nothing elsewhere: falsified** beside a spline (M1). Off a spline it does not act (by inspection). No tour body got slower beyond noise.
7. **No premise about the surface: held.** Zigzag creased sheets, folds and L-shaped trims gave no wrong Clear.
8. **Only from undecided to decided: falsified** at the level of a reading (M1). **Held on the tour**: 84 bodies, [0] against [100], verdicts and all four counts identical, 80 hold.
9. **The teapot: could not tell.** I read that its stops are at the band without PR 10153. I did not wire the rest ask, so I did not test whether that is the whole reason. On this tree it is refused for a departure, as the PR says.
10. **Rows can go red: mostly held.** See M4 and the table.
11. **Docs, rows and body: partly.** The module page is right on what is read. M2 and M3 are the exceptions.

**Mutants against the six rows**

| mutant | red rows |
|---|---|
| net short of its last / first point | 1 / 1 |
| weights left out | 1 |
| direction's length left out | 3, not the gap row |
| gap from above | 5 |
| later half / earlier half dropped | 2 / 2 |
| piece read by its ends | 2 |
| rounding taken back (mine) | **0** |
| no bend cut | 1 |
| no stand-off test | 1 |
| hull reading off | 3, as the PR says |

The piece's error left out of its cover: not planted. These carriers are exact points, so I would expect no row to see it.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Looked at lightly: Q6, Q8. The first two matter most.
- **S1 (Q1, sure).** `clearance.rs:7947` `nearest_apart` with `:7977` `nearest_of_simplex` is a second solver for the point of a hull nearest the origin. `geom_core::linalg::min_norm::min_norm_point` already is one, "a direction a certificate then reads for itself", used by `injective.rs:24963` and `spline/compose/patch.rs:240`. The new one walks two sets without forming every difference, which may be a reason, but nothing says so. The PR's sibling sweep looked for readings of cells and could not match this.
- **S2 (Q2, sure).** The comment at `:1515`, "two hulls overlap by no more than their contents bend", is the whole argument for the cut rule. It holds only for the bend along the gap's direction. The text leaves that out, and so does the code (M1).
- **S3 (Q7, likely).** `:1475` samples a cell's side at 0, ¼, ½ and 1. The missing ¾ is not explained, and an S-shaped side reads differently from its two ends. The class: the ¼ at `:1497` and the piece's five samples are also unexplained choices.
- **S4 (Q7, likely).** `Option<Option<usize>>` at `:1470` means no bend, the piece, or an axis. A small enum would say it. `Rc<(Hull, Vec<Point3<f64>>)>` on `Piece` is likewise two named things in a tuple.
- **S5 (Q7, likely).** `:1473` reads the hull gap again for a pair whose gap `place` has just read and dropped, and finds the direction again with it.
- **S6 (Q5, unsure).** The page's "What is read, in order" does not say that beside a spline the distance is read before the cell is placed. Only the comment by `:1270` does.
- **S7 (Q4, likely).** Stale measurements in prose (M2) are probably not the only ones: other counts of cuts beside spline faces, in comments or tracker rows, may have moved. I would search for "cuts" near "spline" and "coil".

## Spec deviations
- Reported: the hull reading runs only where the normal does not decide; the teapot stays refused.
- Not reported: the brief's bar "no verdict on main moved but from undecided to decided" is not met at the level of a reading (M1).
- Not verified: "no rest over a second on the tour". The PR's own table gives 2.1 s for `spring`'s dearest reading beside a spline face, which is over that bar and is not called out.

## Rubric
- **Idiom and structure: 3.** The gap sits cleanly on `support_gap`; the solver is a second copy and the cut rule lacks its direction.
- **Test quality: 4.** Closed-form distances, two poses, near misses at 9 and 11 ε; no row has a bend across the gap, and one claimed red is not there.
- **Doc and comment honesty: 3.** Careful about what is certified; the stall table, two field docs and two tracker rows were left behind.

## Executed
- Hull and gap fuzz, 65,300 cases, plus 5,000 under each of seven mutants.
- Whole readings against sampled distances: 865 shapes [0] against [100], 1400 [0] against [10]. The sampled distance is an upper bound, so a wrong Clear it did not find would be missed.
- The twist grid and the 200 rest shapes at 1e-9 and 1e-12, the grid at 1e-6 too.
- The six rows and the two wall-arc rows at ε 1e-6 and 1e-12, which the PR lists as not run: 8 of 8 green at each.
- The tour walk with the reading on and off. `spring` 34 s against 89 s, `twisted_tube` 0.80 against 1.42, `twisted_duct` 0.45 against 0.93, with a build running beside them.
- **Read only**: the merge 93f5e335cb (I found nothing wrong in how it joins them), `rect_net`, the covers, `[topology.tiers]`, the trim error.
- **Not run**: the rest ask wired, any slow set whole, bodies at `Interval`, main built as itself.

Wall-clock: about 2 h 10 min, much of it building.
