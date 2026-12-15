# Delta review, PR 8408 `embed/near-run` @ `ec90ea2147` (base main `00bf4c5b75`)

**Verdict: NOT-MERGEABLE-AS-IS, narrowly.** The fix pass closes almost everything and I still found nothing that clears a part that should refuse. One thing remains by your own rule: `WITNESS_CELLS` still decides the verdict on a face with a point past the band, on a chart the unit's rows do not sample (M1). Without M1 this is APPROVE-WITH-FIXES.
Probe branch: `embed/near-run-review-e262c5-delta` (`6224c74b35`, scripts in `review-probes/near-run-delta/`; mutants `NR_MUT=&lt;name&gt;`, `NR_FORCE_BUDGET=1`, trace `NR_TRACE=1`). No PR.

## MAJOR
**M1. A count still decides a verdict on a face with a point past the band. DEMONSTRATED. Class: code.** Probe `cap_rows::review_probe_cap_table`: the unit's cap fixture through `asks_of`, 15 depths from 0.5 to 1e5 bands, both ask orders, seven sphere charts.
- Six charts (pole, antipole, seam, a second tilt, the chart pole on the rim, 1e-6 rad off the pole) are monotone at ε 1e-9: 0.5 and 0.9 bands refuse `WitnessCells`, 1.02 bands and deeper clear. Pole, antipole, seam and tilt are the same at 1e-6 and 1e-12.
- **Sphere charted about (1,2,3) from (3,0,−1), ε 1e-9: caps 1.02, 1.05, 1.1 and 1.2 bands deep refuse `Budget{WitnessCells}`, both orders; 1.5 and deeper clear.** Trace: "whole refused budget" with 999 to 1893 cells still live, so the stop is the count, not exhaustion. The same chart clears from 1.02 at 1e-6 and 1e-12. The unit's row pins 1.2 bands "at every depth and chart" on two charts.
- It is monotone everywhere (one threshold per chart); the threshold moves with the chart.
- Fixture (`part_distance::rows::review_probe_delta_fixtures`): a face 0.9 bands over a face with a 2 mm hole. The point over the hole reads `Clear` alone; the search returns false after 20,497 cell asks. With an 8 mm hole, or the hole on a dyadic centre, it finds it. Equal `far` breaks ties widest-first, which is a uniform grid until the budget. A body with a large in-band plateau away from a shared cell is refused by the walk anyway, so this shows the mechanism, not a second valid body.
- Cost, same cause: the chart 1e-6 rad off the pole at ε 1e-12 did not finish its table in 280 s (101 cell readings at `RUN_CUTS` inside witness searches). Under "boundary high dropped", `a_face_wholly_within…` ran past 540 s. The stated worst case is real.

## MINOR
- **m1 (claim 10; gate).** The endpoint census is **red on the frozen head**: `clearance.rs` reads 58/15 against a pin of 64/21, `injective.rs` 393/152 against 372/142, and `separation.rs` (4/4) has no roster line. By the pins this is main's: `00bf4c5b75` pins 63/20 and 372/142 with no `separation.rs` line, and main's `02c1dd87b3` moved reads into that file. The unit's own +1 is consistent (58 = 57 + 1). I did not run main's tree. The body's gate table does not list this census.
- **m2 (claim 9; test gap).** My mutant "a station not on the face is accepted as a witness" (`on` forced true in `a_point_clear_of`) survives all 45 rows. That is the witness's soundness guard. A row that would catch it: an in-band cap whose window reaches sphere points past the band from the disc.
- **m3 (claims 7, 9).** `by_placement`'s one-disc premise is neither asserted nor varied. "Reach read infinite" survives the 45 rows and the slow named-part rows (wall's foot, part-within-band at both scalars, notched tongue, two-four-eight). The row that would catch it: the `each_run` fixture with `trim_low` 2.0.
- **m4 (claim 6; row).** `the-placement-readings-reach-term-…` says the mutant stopped being red on `each_run` because "that fixture's part is read past the band from the whole carrier before placement runs". The fixture calls `by_placement` directly. What I measured: the old red came from `past_the_band(∞)` reading false and returning `None`. The row also still cites `geom::cover::carrier_reach`, which does not exist.
- **m5 (claim 9; claim).** The body's survivor 6, "one station for the whole part", is an equivalent mutant as defined: `run` is `None` wherever a piece is not adjacent, so dropping `if adjacent` changes nothing. The real mutation (the first placement kept for the whole part) is red on `each_run_of_a_part_is_placed_on_its_own`. The "owed: a two-run body" line is wrong; the fixture row pins it.
- **m6 (claim 3; text).** `RunCuts` says "was cut N times, its budget" also where the reading stopped with nothing left to cut or at its rounding floor. `WitnessCells` says "over N of its cells, its budget" also where the search ran out of cells first.
- **m7 (claim 5).** `geom::cover::{low_end, high_end}` are public with no reader outside `carrier.rs`. `off_flat` (`part_distance.rs:125-131`) still open-codes the ladder. The two homes disagree in words: `carrier.rs` says a clamped enclosure's ends "are no reading of it"; `part_distance.rs`'s `lo` says its bracket "still holds the true one".

## Claim 1
| Item | State | Evidence |
|---|---|---|
| 1 gates (my M1) | fixed, bar m1 | run-gates (`GATE_BASE=00bf4c5b75`), payload-rung, work lint, rustfmt, clippy `-D warnings`: all pass, run by me on the head. Census red (m1). |
| 2 wholeness (my M2) | fixed in part | M1. Sample count and `WITNESS_HALVINGS` are gone (grep). Old-count mutant red at 1e-9 and at 1e-6. |
| 3 third distance (my M3) | fixed | row quotes the clause, names both waiters and both shapes; body and unit row disclose it. Its "near line 1017" is line 1039 on the head. |
| 4 refusals by cause | fixed in part | m6. |
| 5 budget refusal held | fixed | run: below. |
| 6 fast named-refusal pin | fixed | `the_engine_names_a_part_in_the_band_of_the_ls_pair`, 0.013 s alone; red under asks-off and "held refusal dropped". No end-to-end budget pin (disclosed). |
| 7 control poses | fixed | three named poses asserted; below 1e-9 it stands down through `vacuity::stood_down`. |
| 8 rows pin what they say | fixed in part | `names_a_part_in_band` pins a `Sliver{near}` that is consistent by topology; any consistent part passes, so not the expected key. |
| 9 endpoint reads | fixed in part | reason stated at `lo`; m7. NearRun keeps not-poison brackets (not "only certifying"), reason at `pair`. The census still sees none of them. |
| 10 docs and rows | fixed in part | m4. |
| 11 small things | fixed in part | move matches line for line apart from visibility and the half-turn edit; half turn is guarded by a filter, not an assert; halvers are one; premise: m3. |
| Not taken (trait, seam spelling, test door, order) | reasons hold | |

## NOTE: claims 2 to 10
2. M1. Halving by parameter side and reversing the order are both red on the cap table, so the new order is pinned on those two charts. The fixture has no Interval form. I did not build the cap as a body; the body says tier 3 refuses the fixture on both trees, unverified by me.
3. Hold, run: with every in-band reading forced to a budget refusal (`NR_FORCE_BUDGET`), the crossing rows (closed spine, carvetail fold and loft, five flaps) still read `Crosses`; with "budget not held" on top they go red. So the hold works and a walk's certification cannot lift it (`held.or(lower_refusal)` behind `violation`). No natural fixture reaches it, as the body says. Arithmetic of the worst case: correct (0.25 + 0.25 + 1 = 1.5).
4. Held. Unbounded reads: floors of unbounded boxes are finite on every carrier (probe), so nothing clears by an infinite floor. One changed answer: a face with every cell `Outside` and no boundary now reads **Clear** (it read `Undecided` at `1c3d2264e3`). I could not reach it from a body. Clamped brackets: by inspection the argument holds for norms, roots and affine forms; I found no clamp that hides a value under ε. Mutants: floor ×2 is red (plane sliver); "∞ not past" survives (cost only).
5. m7, m1. No new textual `.lo()/.hi()` read; every read here goes through `structure_bracket` or `certified_bracket`, which the census does not count.
6. Third-distance row: fixed. Pinch row closed; its body still carries the false "both designers rejected" sentence under the closing line. Lever, curved-edge and arc rows closed; the three banded rows carry P2, P3, P3; m4.
7. Above. Silent skips are loud: `RunPart::Unread`, `PoisonEnclosure`, `SharedCell::Face`.
8. Alone, this box, asks on / off: fin crown 0.87 / 0.15 s (under the 1 s ceiling here, above the body's 0.50–0.66); closed spine 1.18 / 0.32 (moved to the slow set, cost not cut: spline faces go to the cells, as the body says); turned notch 0.50 / 0.14; in-band face 1.1 s as restated; cap clear 1.25 s; cap in band 7.0 s. Not checked: the three `pair_section` rows at 1e-12.
9. Tier A is 45 rows (unit rows less the five slowest, plus the sweep's crossing rows, lens and two bricks); baseline 45/45. Red by name: 1 (four rows, `each_run` among them), 8, 9, 10, 11, 12, 13 (also at 1e-6), 15–18, 19, 20. Survive: 3, 4, 5, 6 (equivalent, m5), 7, 14, 21, as the body says. Mutant 2 I killed at 540 s (M1's cost). Mine: witness-any survives (m2); prune dropped survives (cost only); order reversed, halve by parameter, floor ×2, true one-station: red. Widened spot-check: mutant 4 on the slow named-part rows, 5/5 pass. Tree diffed clean after (the switches live only on the probe branch).
10. Not run: the doc gate, `check-slow-set-names` and the fast-set bars (they need the whole-workspace listing or the hosted runner).

## Style (exercised Q1, Q2, Q3, Q5, Q6)
- `part_distance.rs:194-233` and `carrier.rs:20-47`. Two spellings of "an enclosure's end", with opposite stated reasons, and not every site goes through either. sure.
- `clearance.rs:1172-1192`. `WitnessCells` and `Sliver{near}` now read as their cause; `RunCuts` does not on two of its three stops. sure.
- `extent/near_run.rs`. One subject now, and its module doc says what it holds. Its rows still live in `extent.rs`'s test module. likely.
- `cap_rows`. The row named "at every depth and chart" asserts two charts; a third breaks it. sure.
- `rows.rs:933`. `names_a_part_in_band` asserts consistency, less than "the named part". likely.
- The reach row's re-measurement note is a cause nobody measured. sure.

## Rubric
- Idiom and structure: 4. The move and the typed refusals are clean; endpoint helpers are still two families.
- Test quality: 3. Every author mutant behaves as stated; two soundness guards (witness on-face, reach) have no row.
- Doc and comment honesty: 4. The body now matches the head where I checked, bar m4 and m5.

## Executed vs read
Executed on `ec90ea2147`: one gate-profile build and one probe build; run-gates, payload-rung, work lint, rustfmt, clippy, census; the cap table (7 charts × 15 depths × 2 orders at 1e-9, 4 charts at 1e-12, 6 at 1e-6); the fixture probe; 31 mutants on 45 rows; forced-budget pair; alone timings asks on and off. Read only: the rows, the move diff, the refusal texts, the PR body and fix brief. Not done: a main tree; Interval caps; the doc gate; the stop-frequency table; topo, geom-brep, sweep whole; the tour; the hosted run (yours).
Wall clock: about 75 minutes. Tokens: the harness does not show them.
