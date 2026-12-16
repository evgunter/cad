# Delta review 2, PR 8408 `embed/near-run` @ `e921a69dc6` (main `ce76702ed2` merged)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The wholeness MAJOR is closed on everything I could build: no count, chart, depth, order or ε moved a verdict. What is left is minor (below). The merge-of-main addendum is not in this report: no merge sha had reached me when I finished; send it and I will read the conflict resolutions against both parents.
Probe branch: `embed/near-run-review-e262c5-delta2` (`fcdc59079d`, scripts in `review-probes/near-run-delta2/`; mutants `NR_MUT=<name>`). No PR.
Note: the PR body on GitHub was still fix pass 1's when I read it, so claims below are checked against your brief and the tree, not against a new body or a new mutant table.

## MAJOR
None.

## MINOR
- **m1 (claims 2, 3; doc).** `a_point_clear_of`'s doc credits the order (the carrier-floor key) with meeting the rule. With the key dropped (your M16) every row passes, the 17-chart slow scan at budget /4 included (I ran it, 231 s). What keeps the count from deciding is the foot bound: my "foot bound read without its Inside check" and "foot bound read from below" are both red. The doc should say the bound does it and the key saves cells.
- **m2 (claim 2; by inspection, not built).** The key and the foot bound both need the other face's carrier to have a closed form. Against a spline face `carrier_floor` is 0 and `stands_within` is unbounded, so every on-face cell ties and the order falls back to widest-first, the grid of the last round. No fixture has a no-part face over a spline face; I could not build one. Worth a row or a filed line.
- **m3 (claim 3; row).** `a_face_wholly_within_the_band_of_the_other_refuses_naming_it` asserts `StrangerPart::Face(_)` and `length.1 <= band`: any face, either side. It does not assert which face or `of`.
- **m4 (claim 6; row).** `the_carvetail_fold_is_refused_at_its_seam_or_the_pair_budget_and_never_holds` now accepts a third outcome, a named sliver with `length.1 < ε` at any ε. That is sound (it is a refusal, and the walk's crossing still outranks a held refusal: `violation` is matched first). The name no longer lists what the row accepts.
- **m5 (letter F).** `geom::cover::{low_end, high_end}` are still `pub` and re-exported with no reader outside `geom`; only docs cite them.
- **m6 (style).** `cap_rows::cap_scan_causes` is an `#[ignore]`d probe that asserts nothing, the class removed last round (`probe_the_fixtures`).

## Claim 1
| Letter | State | Evidence |
|---|---|---|
| A no count decides | fixed | run: below |
| B on-face guard row | fixed | `on` forced true: red on `a_point_off_the_cap_is_no_witness_for_it` and the fast cap row |
| C refusals by cause | fixed | `Whole::{Found, WithinBand, Floor, Spent}`; `RunStop::{Cuts, Floor}`; `WitnessCells` now says "with cells still live that may hold one"; `RunFloor`, `WitnessFloor` typed. Read, not run |
| D hold pinned | fixed | "budget not held": red on `a_proved_crossing_outranks_a_refusal_the_asks_hold` at both scalars; the stand-in is `#[cfg(test)]` only (`clearance.rs:216-258`, read at `:2516`) |
| E one-disc premise | fixed | "reach read infinite": red on `each_run_of_a_part_is_placed_on_its_own` (its `trim_low` 2.0 arm). Varied by the row, not asserted in code; the site says why |
| F endpoint reads | fixed in part | m5. Reasons at `off_level`, `off_flat` and `lo` are true of the values read (differences of norms; an affine form); `carrier.rs` and `lo` now say one thing; NearRun's clamped reads are reasoned at `near_run.rs:716` |
| G rows | fixed in part | controls: `stood_down` is gone from `rows.rs` (0 hits). Named-part rows: not re-read line by line this round. m3 |
| H fast set | fixed in part | the two flush rows are back in the per-PR gate; thin slab, needle and mirrored turned flush are in the slow set by main's own entry (same lines on `ce76702ed2`). Costs not re-timed by me |
| I text | fixed | reach row cites `part_distance::carrier_reach`; "near line 1017" gone; the pinch row quotes the false sentence as false |
| J re-runs | not checked | no main tree here; see "not done" |
| My last M1 | fixed | below |
| My last m1 census | as stated | below |
| My last m2, m3 | fixed | B, E |
| My last m4, m5, m6, m7 | fixed, bar m5 above | |

## NOTE: claims 2 to 9
2. **Held.** My own scan (`cap_rows::review_probe_cap_scan_2`): 20 new charts in five adversarial families (chart pole inside the cap at random offsets, pole on or near the rim, seam through the cap at a high latitude, equator skew, generic), 17 depths from 0.5 to 3000 bands, both orders, at ε 1e-9, 1e-12 and 1e-6, at budgets 4096 and 1024.
   - Every cap 1.02 bands or deeper clears: 280 of 280 at each ε.
   - Every cap 0.98 or shallower refuses `Budget{WitnessCells}`: 60 of 60 at each ε.
   - No verdict moved between the two budgets. Nothing unbuilt.
   - Most cells read before a witness: 823 (1e-9), 470 (1e-12), 720 (1e-6). That is above your 305 and under 1024; at /16 (256) those caps would flip, which I did not run. ×16 not run either.
   - In-band caps refuse by the budget, not as `WithinBand`: true to the text, and it is the cap rows' cost.
   - Clearing a face that should refuse: `Found` still needs `Read::Clear` on a station that is `Inside` or placed `In`; the foot bound only prunes, and it needs a certified chart box, a non-singular foot and an `Inside` cell. I found no path. A carrier floor past the band orders only.
   - The fixture unbuilt at 1e-6 near the pole: last round that chart panicked inside `sphere_cap_framed`, before any ask, so it hides no verdict of the asks; my pole-in-cap family (offsets up to 0.9 of the rim radius) builds and passes at 1e-6.
3. Survivors, on 49 fast rows (baseline 49/49) plus the slow scan where noted:
   - M5 quarter-reach dropped: survives. Cost-only: below `L` under the band the one-disc argument still holds; only pieces that can never be placed are cut longer.
   - M7 plane part unread: survives. Missing row, already filed P2; it can only lower a low end.
   - M12: by my reading of it (a part read in the band taken as clear in `ask`) it is red on nine rows, not on your new row. If your M12 is at the witness station instead, I did not run that; say which site.
   - M14 band-scale stop restored: survives, the slow scan too (239 s). Equivalent on every row: no witness on these bodies lies in a cell narrower than the band.
   - M16: m1. Cost-only on what I ran.
   - M18 floor-first dropped: survives. Work-saving only; the later readings decide the same.
   - Mine, all red: foot bound without its Inside check (fast cap row, hole row); foot bound from below (fast cap row); in-band bound without the cell's width (five rows); off-face order dropped (fast cap row).
   - Counters: every `part_stats`, `witness_stats` and `ask_stand_in` use is under `#[cfg(test)]`; in production the `count!` and `stop!` macros expand to nothing and the budget is the constant. No counter, allocation or branch is left in production. They do put about forty lines of test scaffolding inside `a_point_clear_of`.
4. C, D above. Naming the face in the exhausted case: the doc reads it from "a face refuses as within the band only where every point of it is decided so". The clause says the face refuses as within the band; that the refusal is a `Sliver` whose "part" is the face (`StrangerPart::Face`) is the author's shape, not the clause's words. Reasonable, and it should be said as such.
5. F above.
6. m4.
7. B, E, G above.
8. Not done: the red spot-checks against main, the tongue's cost, the fast-set bars.
9. Run on the head by me: `scripts/run-gates.sh` (`GATE_BASE=ce76702ed2`), `payload-rung-sweep.py --check`, `work.py lint`, rustfmt, clippy `-D warnings`: all pass. Census: red on one line, `injective.rs` 421/176 against a pin of 417/176; `clearance.rs` reads 58/15 and matches (main pins 57/14). The unit's whole diff to `injective.rs` against main is `pub(crate) mod near_run;`, so the drift is main's. Both of the author's claims hold. Not run: the doc gate, the fast-set bars, `check-slow-set-names`.

## Style (exercised Q2, Q3, Q5, Q6)
- `part_distance.rs:876-896`. The search's doc says what orders it; it does not say that the bound, not the order, is what meets the rule. likely.
- `part_distance.rs:958-988`. Test counters interleaved through a production function by `cfg` macros; a reader has to skip them to follow the search. unsure.
- `clearance.rs:1264-1280`. `WitnessCells`, `WitnessFloor`, `RunCuts`, `RunFloor` now each read as their cause at the call site. sure.
- `part_distance.rs:98-104, 128-130`. The reasons at `off_level` and `off_flat` are reasons: each names the kind of value and why its true value is in every operation's domain. sure.
- The fold row and the within-band row each assert less than their names say (m3, m4). sure.

## Rubric
- Idiom and structure: 4. Typed stops and one stated rule for endpoint reads; test scaffolding sits inside the search.
- Test quality: 4. Every guard I named last round now has a row that goes red; the survivors are cost-only or filed.
- Doc and comment honesty: 4. m1 and the unrefreshed PR body.

## Executed vs read
Executed on `e921a69dc6`: one probe build; my cap scan at three ε and two budgets; 15 mutants on 49 rows; M14 and M16 on the slow scan row; the census; the script gates, payload rung, work lint, rustfmt, clippy. Read only: the search, the stops and texts, the stand-in, the endpoint reasons, the fold row, the slow-set edits, the row files. Not done: budgets /16 and ×16; the other reviewer's probes; a main tree and the red spot-checks; the tongue's cost and the fast-set bars; the doc gate and slow-set names; the merge addendum; the hosted run (yours).
Wall clock: about 85 minutes. Tokens: the harness does not show them.
