

**Verdict: APPROVE-WITH-FIXES.** I could not get a crossing deeper than ε certified, and I found no valid pair that main certifies and this loses. The fixes are to text (three statements) and one duplicated formula.

Head `a80bfb2a1f`. "Off" means the new form and the second enclosure switched off by an environment variable in one binary. I did not build the merge base.

## Findings

**MINOR 1. "Nothing is conceded that was not before" is not so.** `injective.rs:14413-14421`. Sure, demonstrated.
- The formed value divides `Q` by a lower bound of its factor, so it over-reads `|ψ|`, by about 2 on a cylinder or sphere and on a cone near ψ = 0. In practice main refused from about ε/2. The met value is ψ itself, so the whole ε is now conceded.
- In a body: I took the tip and the base of a 20° cone cut 0.3 off square, and moved the cone's surface 1.5 ε along the cut's normal.
  - With the meet off, both are refused.
  - With the meet on, they are `Embedded`, and also with `FocalTrig` off.
- This is sound by the README's rule. The move is at most about 0.9 ε square to the cone, by hand calculation. But verdicts on spoiled bodies do change, through every `Trig`, and the PR body should say so.

**MINOR 2. `psi_formed`'s doc states what would make the meet unsound.** `:14423`, "`ψ` or a multiple of it". Sure, by inspection and run.
- For the quadrics and the torus it is neither. `over` returns a symmetric interval `±|Q|/d`, which holds ψ. For a plane it is ψ.
- If it really were only a multiple, `Trig::psi`'s "two enclosures of that one value" would be false.
- `over`'s own doc (`:14341`) still names `Trig::psi` as its reader. That is now `psi_formed`.

**MINOR 3. Stale or misleading docs on the new form.** Sure, by inspection.
- `:79990-79991`: the test's doc still says a focal image on a cone "is read by its enclosures alone (`Form::Row`)". The PR changed the assertions below it, not this sentence.
- `:14604`: "…is read as a `Form::Row`. So is a focal image on a cone" says the opposite of the code. The list of arms "asked in that order" also omits the new one.
- `Form::Row`'s doc (`:14587-14590`) gives "read in a frame" as the only refusal. A slant with a linear term is another, and the PR's own test asserts it.

**MINOR 4. Some refusals now cost far more.** Sure on the counts, demonstrated.
- "None splits more" holds for the PR's 81 tests, not in general.
- For 20° and 50° cones turned by half their sum, at 1e-9 and a cap of 20,000 pairs:

| Op, axis | Splits, off | Splits, on |
|---|---|---|
| union, `z` | 285 | 19,981 |
| union, aslant | 404 | 19,981 |
| second less first, `z` | 907 | 19,990 |
| second less first, aslant | 2,113 | 19,990 |

- The unions went from about 5 s to about 1 min, on a loaded machine. The refusal now names the budget or a gap, and no longer the edge.
- The cause is sound: the ellipse no longer stops the question first. PR 12045 may remove it. The PR body's cost section should mention it.

**NOTE 5. Claims that held**
- **Ellipse and `off`** (item 1). I derived the identity independently, and it is exact.
  - 55,807 rows: half-angles from 1e-6 to within 1e-6 of 90°, both holds, β at 0 and to 1 − 1e-9, both senses, level negative and zero, rows that are no section, interval slope, row and β, and `t` up to 80 wide.
  - No point was past `off`, and the axial part always held zero. The largest miss was at least 0.707 of `off`, as `|A|+|B|` must give.
- **Two enclosures** (items 2 and 3). 400,000 cases against my own f64 ψ, in every arm but the anchored one, which I read only: never disjoint, and ψ always inside both.
  - With an axis, apex, centre or spine in `t`, the second enclosure certified in none of the curved arms.
  - Infinite and overflowing ends leave the formed value. A NaN `t` certifies nothing. A NaN beside a good reading leaves the good one. Disjoint readings give NaN without the assertion.
- **Slack** (item 4): held for all five kinds and for a normal of length 7, with rows off by up to the figure's size.
- **Readers** (item 5): the ones I read ask `is_zero`, or take the value as an enclosure. None needs symmetry or a multiple.
- **One ε** (item 6), on the cone's face: 0.6+0.6, 0.95+0.3 and 0.3+0.95 are all refused, at three cones.
- **Crossing cells** (item 7): 18,000 cells at each of the three ε, against planes, cylinders, spheres, cones and tori through the arc.
  - Nothing off by 1.1 ε or more was signed. The deepest sampled point on the wrong side was 0.98 ε.
- **Bodies** (item 8), at 1e-9, 1e-6 and 1.37e-12:
  - 30 halves of cones and frusta cut aslant: all embedded, on and off. At 1e-9, 2,262 splits against 4,012.
  - 32 two-cone operations: 8 unions go from refused to embedded. The other 24 verdicts are the same. 8 of those are `Crosses` at the apex, on and off.
  - Section planes moved 1.5 and 20 ε, either way: 64 of 64 refused at each ε.
  - Cones moved 20 ε into the cut: every one that truly crosses was refused.

**NOTE 6. Mutants.** Sure, demonstrated. All are red in the PR's own rows:

| Mutant | PR rows red |
|---|---|
| `off` without `\|B\|` | 2 |
| `off` without the cosine miss | 3 |
| rate read at the middle | 1 |
| slack without the gradient | 1 |
| slack dropped | 2 |
| slack held to ε beside the value | 1 |
| formed value alone | 1 |
| mean value form alone | 4 |
| form off | 9 |

"Formed alone", "rate at the middle", "no gradient" and "slack beside" each rest on a single row.

**NOTE 7. Tracker.** Likely, by inspection. The new row closes a row that exists only on PR 10686's branch, and says so. If 10686 is dropped, that name dangles. The README's principles still cover the code. The audit row is accurate.

## Ratings

- **Idiom and structure: 4.** It fits beside `CapImage` and `WallImage`, with one sum and one meet. The Kepler formula is a second copy.
- **Test quality: 5.** The oracles are the cone's evaluator and the surfaces, not the closed form. Every mutant was caught.
- **Honesty of docs and comments: 3.** `FocalTrig`'s argument is exact and complete, but findings 1 to 3 are statements the code contradicts.

## Style

- **Q1, the one that matters most.** `:17033-17037` re-derives `e` and `√(1 − e²)` from β. `geom_brep`'s private `kepler` (`pcurve_cache.rs:10534`) already does, and its doc rejects the `(1 − β²)/(1 + β²)` spelling used here, for its error near `|β| = 1`. The absolute error is harmless here, and my samples near one agree. `closed_bound.rs:473` writes the same identity a third way, so the class is "Kepler's relation, spelled at each use". Sure.
- **Q2.** `FocalTrig`'s doc is longer than its code, but it earns this. "Two enclosures of one value" is enforced only by a debug assertion. Sure.
- **Q3.** No assertion I read is vacuous. The value row also asks that every separator was read at least once. Sure.
- **Q4.** Finding 3. I would sweep for other prose that calls a cone's section row "enclosures alone". Likely.
- **Q5.** The "read in a frame" guard has no case I could find on a cone. Unsure.
- **Q6.** The flared cuts without a test are disclosed and have a row. The split and time figures have no register, and nothing computes with them. Likely.
- **Q7.** Four `Form` variants now each hold a chart and a boxed image, matched in parallel in `psi` and `chart`. A fifth would make me want one image type. Unsure.
- **Q8.** `injective.rs` is over 90,000 lines. Putting the new rows in their own file is right; the kernel half could follow. Sure.

## Not checked

- `f64` or symbolic scalars directly. The code here is `Interval` only.
- The sums with the miss on the plane's face, and any of those sums in a body.
- Cells past an edge's end, onto the next edge or past the apex, beyond the PR's own rows.
- The rest of the 64 operations. My two poses at half the sum of the angles ran only at 1e-9; the 45°/30° pair did not finish.
- The flared pipe, and the merges with 10686 and 12045.
- `injective`'s full set ran at 1e-9 only (1,163 passed). At the other two ε I ran the focal and torus-carrier rows (52 passed at each).
- Clippy, the doc gate, and the PR's own `sweep` rows. `work.py lint` passes.


