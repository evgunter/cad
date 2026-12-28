

**Verdict: APPROVE-WITH-FIXES.** The geometric argument holds, and no crossing body I built was certified. But the point door can place a station of a face on the wrong nappe. The PR lets that produce a wrong `Outside` inside the apex band, where main dropped nothing. Fix MAJOR 1 before merging. It needs ε near the admission floor, a far-off body and a flat cone.

Tested at `52a7b6fbd1`, with run-time switches. "Off" is the new reading disabled, standing in for the merge base; I did not build the base separately.

## Findings

**MAJOR 1. A cell in the face is read `Outside` within the band.** `cell_region.rs:227-235`, by way of `ruled_region.rs:660,695` and `region.rs:464`. Result demonstrated; mechanism by inspection. Sure of the result, likely of the mechanism.
- **Mechanism.**
  - `placement_band`'s doc (`cell_region.rs:542`) says the sign of the height is the nappe "past any rounding". The door reads that height twice.
  - `QueryFoot::read` asks the chart first. If the height is undecided, the chart is `singular`, and the foot becomes the chart's own point, on the nappe that opens along the stored axis.
  - `reaches_nappe` then decides the height of that new point. Where the true height is within rounding of the trim's error, the first reading is undecided and the second decides, always for the opening nappe.
  - A face on the mirror nappe then reads as having no edge there, so the answer is `Outside`.
- **Run** at ε 1.37e-12, origins up to 900 m per axis, sectors on the mirror nappe, stations aimed at heights within a few roundings of the trim's error:

| | asked | wrong `Outside` | of them within 10 ε |
|---|---|---|---|
| on | 35,700 | 21 | 7 |
| off | 35,700 | 14 | 0 |

- **Example:** half-angle 1.45, 9.28 ε up the slant, height 1.03 of the trim's error, cone stored at its apex near (−891, −867, 212).
- **Already on main past the band**, for both signs. My random far row also read `Inside` on the wrong nappe, 0 to 6 times per run of about 190 patches; the one seed I compared read the same with the reading off.
- **Not seen:** at 1e-9 or 1e-6 with the same origins; at 1.37e-12 with origins within 10 m; at `Interval`; or at half-angles of 1.4 and below.
- I have not shown a crossing certified through this. The affected strip is about a rounding wide.
- No row in the PR puts a face on the mirror nappe, holds a cone at a circle, or stands far off.

**MINOR 1. Two rows claim a red they do not give.** `surface_stratum_rows.rs:1251` and `:1079`. Sure, demonstrated.
- The random row says "Red if the ball or a ruling is not asked". With the ball dropped or halved it stays green at 1e-9 and 1.37e-12. Only `a_cell_over_a_cones_apex_is_placed_nowhere` goes red.
- The first row says "or if a ruling is passed over". With rulings that end at the apex dropped as stops, it stays green. Only the random row goes red.

**MINOR 2. The random row's oracle misses many cells that hold the face.** `surface_stratum_rows.rs:1284`. Sure, demonstrated. In a copy of its sampling, 76 to 89 of about 300 cells that hold the sector were not seen, because of the 1.1 ε margin and the 13×13 grid. An exact chart-interval test (does the cell's `u` range meet the sector's, and is `v > 0`) misses none.

**NOTE 1. Readers of `Outside` the text leaves out.** By inspection, sure. None uses it as evidence of a crossing or a touch, so claim 4 holds in substance.
- `Bracket::witness` (`clearance.rs`) takes `Outside` as "this station is not on the face". An undecided cell's station is asked at the band and may count as `OnEdge` or `OnVertex`. So `hi` can now be larger or absent, and is still valid.
- `min_separation` panics as a kernel defect (`clearance.rs:5750`) if nothing is priced and nothing witnessed.
- `a_point_clear_of` drops cells on `Outside`. The tracker's table (line 215) lists it under `Inside` only.

**NOTE 2. A valid union still refuses beside the apex.** Cones of 30° and 45° turned 0.5 about z refuse with `BandGap` when off and `BracketBudget` when on, for the same two faces. This fits the "second cause" the PR body names.

## The claims

1. **The argument:** holds, apart from the door. About 24,000 cells per run were placed `Outside` within the band at 1e-9 and 1e-6, and about 16,000 to 24,000 at the least ε, with no wrong one. All those faces were on the opening nappe. They covered narrow and near-whole sectors, edges 0.2 to 15 ε from the apex, cones held at a circle, and caps. With the apex vertex moved up to 0.99 ε, about 5,700 to 6,000 more had none wrong. Not built: a rim loop smaller than ε, a fitted spline ending near the apex, one face on both nappes.
2. **Which nappe:** fails as in MAJOR 1.
3. **The ball holds the cell:** yes. Centre, radius and apex are all interval enclosures, including an apex derived from a circle.
4. **`Outside` licenses only a drop:** see NOTE 1.
5. **`Inside` now `Undecided`:** no pair is lost. Main returned `Undecided` for every such cell before asking the witness.
6. **Bodies.**
   - **Crossing:** a narrow cone poking through a wide one, against a closed-form oracle. Three aperture pairs at 1e-9, two of them only in part at 1.37e-12, and one pair at `Interval` (1e-9). Shifts of 3, 12, 40 and 1,000 ε and 1e-3, sideways shifts, and turns about a shared apex (`Interval`: 3, 12 and 1,000 ε only). None was `Embedded`; each was `Crosses` or refused on budget. The nested controls were `Embedded`.
   - **Sharing an apex:** five pairs of cones, four operations each. Apart from NOTE 2, every verdict and split count was the same on and off.
   - **Wedge cut through the apex:** 12 bodies. Two valid 60° ones refuse when off and embed when on. None went the other way. At 1.37e-12, one of the 12 still refuses.
7. **The rows and mutants**, at 1e-9 and 1.37e-12: the PR's six and my three (radius halved, wrong nappe, vertex error zero) each turn at least one `topo` row red. The `sweep` row passes when on and fails when off, at 1e-9.
8. **Docs:** the module docs and the audit line are true. `placement_band`'s "past any rounding" is not. The tracker's older section still says no cell within 10 ε is "ever placed `Outside`" (lines 101-103); the new section below it corrects that.

## Ratings

- **Idiom and structure: 4.** A small change at the right place, but the comparison is a copy (Style 1).
- **Test quality: 3.** Good mutant coverage overall, but two rows overclaim and the mirror nappe is missing.
- **Honesty of docs and comments: 4.** The body is candid about how little it frees. The "Red if" lines and "past any rounding" are wrong.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

1. **Q1, matters most.** `cell_region.rs:735`: `off_the_apex` spells out what `stop_clear` (`:1085`) already does with `StopError::Certified(0.0)`: certified low end of distance less reach, above an error. `Ball::clear_of_point` is that call on a point. Two spellings of one comparison can drift. Sure.
2. **Q2.** About 33 lines of doc defend six lines of code, and the `Inside`/`Outside` asymmetry is argued in the doc while the code for it sits in the caller's `match`. Likely.
3. **Q7.** `past_the_band` is a bare `bool` that means "`Inside` may be trusted", and it is read in two places. A name for what it licenses would read better. Unsure.
4. **Q4.** The nappe is decided at the chart, again at the foot, and by raw sign in `Surface::foot`. MAJOR 1 is these disagreeing. Other users of `QueryFoot::read` on a cone, such as `path_on_face`, deserve the same look. Likely.

## Not checked

- `run-gates.sh`, clippy, the doc gate, and the cost table. `work.py lint` passes.
- The gate's five bodies on its own branch.
- The `sweep` row at 1e-6 and 1.37e-12.
- Crossing bodies at 1.37e-12: the 10°-in-30° pair past its 3 ε case and the 45°-in-80° pair are not individually confirmed, though the run passed as a whole.
- Two faces that share an apex vertex and truly cross beside it: I could not build one through the kernel.
- 40° and 40° cones turned 0.7: both differences read `Crosses`, on and off alike. I did not pursue whether that is right.

