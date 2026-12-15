**Fix pass 2: near-run (PR 8408), from both delta reports combined.** The frozen head was `ec90ea2147` (main `00bf4c5b75` merged). Both delta reports say NOT-MERGEABLE-AS-IS, on the same demonstrated MAJOR: the wholeness search still lets a count, and the chart, decide whether a face with a point past the band is cleared. Neither reviewer found anything that clears a part that should refuse. Everything else from the first round is fixed or fixed in part.

Below is what is TAKEN, then what is NOT and why. Each item names its source as (R1 …) or (R2 …). You are not given the reports; this brief is the whole of what you owe.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Stop the re-runs on `ec90ea2147` now.** The head they read will not be the one that merges. Keep whatever output already exists, and say in your report what finished.
- **Gates:**
  - `scripts/gates/` whole, as `ci.yml`'s lint job runs it, including its `payload-rung-sweep.py --check` step (`GATE_BASE` = main's sha);
  - rustfmt;
  - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
  - the doc gate;
  - `work.py lint`;
  - geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`, run with `--run-ignored all --ignore-default-filter`;
  - `scripts/check-fast-set-times.py`'s bars, read the way the hosted job reads them;
  - `scripts/check-slow-set-names.py`.

  A red is fixed at its cause, never by raising a pin or a list entry the change does not owe. Name each probe's command and where its output lives.
- **The census is main's red, not yours** (R1 m1, R2 m4). Main's pins lag main's tree: injective reads 393/152 against a pin of 372/142, clearance 57/14 against 63/20, and separation.rs has no row. PR 8359 corrects them. When you next merge main, after 8359 lands, set your pins to the tool's count on the merged tree. Your own share is +1/+1 at clearance.rs. Until then, report the census against main's own count, not against its pin.

Both reviewers left probes on branches with no PR. You may take rows from them, renamed to this file's naming, but none of their production-code mutant switches:
- `embed/near-run-review-e262c5-delta` (`6224c74b35`, scripts in `review-probes/near-run-delta/`): `cap_rows::review_probe_cap_table` (seven sphere charts, among them the chart about (1,2,3) from (3,0,−1)) and `part_distance::rows::review_probe_delta_fixtures` (a face 0.9 bands over a face with a 2 mm hole);
- `embed/near-run-review-d26f49-delta` (`a3fcbafc81`): `near_run_bodies::cap_rows::review_probe_cap_scan` (12 charts: the two pinned and 10 tilted frames from a fixed seed), the witness-budget knob `NRR_WITNESS_CELLS`, and the `force_undecided` probe.

## TAKEN

### A. No count decides the wholeness verdict (R1 M1, R2 X1; both demonstrated; bilateral MAJOR)

**What they ran.** Both took the unit's own cap fixture (`sphere_cap_framed`, through `asks_of`, in both ask orders) and read it under charts the unit's rows do not sample. Every cap deeper than one band has a point past the band from its disc: the pole.
- **R1, ε 1e-9:** on the sphere charted about (1,2,3) from (3,0,−1), caps 1.02, 1.05, 1.1 and 1.2 bands deep refuse `Budget{WitnessCells}` in both orders, while 1.5 and deeper clear. When the budget stops the search, 999–1893 cells are still live. The same chart clears from 1.02 at 1e-6 and at 1e-12.
- **R2, ε 1e-9, at the budget of 4096 cells:**
  - six caps refuse: tilted 1 at 1.5 and 1.7 bands, tilted 6 at 1.15–1.3, tilted 8 at 2;
  - depth is not monotone: tilted 1 clears at 1.1–1.3, refuses at 1.5–1.7, and clears again at 2.
- **R2, the budget varied:**
  - at 65536 cells, tilted 1 and tilted 8 clear, so the count decided those;
  - tilted 6 at 1.15–1.3 still refuses at 65536, so something besides the count refuses valid caps too: the order, or the stop at the band's scale;
  - at 1024 cells, more caps refuse.
- **R2, at ε 1e-12:**
  - tilted 2 and tilted 4 refuse at every depth up to 1.5;
  - tilted 1 refuses at 1.3–1.7;
  - tilted 0 and tilted 7 refuse at 2;
  - tilted 8 refuses at 2.5 and 3.
- **R2, at ε 1e-6:** tilted 0 refuses at 1.5 and 1.7, and tilted 3 at 1.05.
- **R1's fixture** shows the mechanism: a face 0.9 bands over a face with a 2 mm hole. The point over the hole reads `Clear` alone, yet the search gives up after 20,497 cell asks. Equal `far` keys break ties widest-first, which makes a uniform grid until the budget.
- **The cost has the same cause.** R1's chart 1e-6 rad off the pole, at ε 1e-12, did not finish its table in 280 s.
- **The row** `a_cap_with_a_point_past_the_band_is_found_clear_at_every_depth_and_chart` asserts two charts. Both reviewers broke its name with a third.

**What is owed.** A face with a point past the band by a margin is read clear on every chart, at every ε, in both orders, and the verdict does not move when `WITNESS_CELLS` moves. The ratified rule is that no count chosen ahead of the decision decides a verdict; this is that rule.

**Cause first, then fix.** Before you change anything, put each refusal class above under a counter on the reviewers' probe rows, and report what stopped the search:
- the count;
- the ordering key. For example, `far` is updated only from an on-face station that reads `InBand`. A station that reads `Clear` without being `on` the face leaves its cell at its parent's key. Ties then go widest-first.
- the stop at the band's scale. A cell no wider than the band is read once and dropped if its station is not `on`, or not past the band.
- the `on` test itself: which stations does the region refuse to place at depth?
- precision at 1e-12.

Then fix each cause where it is. The fix is yours to choose, but it has to meet the bar below.

- One reading of the bar: order the search by a certified upper bound on how far each cell's points can stand from the other face. Then the search goes straight to the far point instead of gridding.
- With such an order, a budget stop is reached only where the face's farthest point is within a cell's width of the band. That is a refusal at the band's scale, and the band is there to absorb it.

**If you find no search that meets the bar, STOP and report.** That is a design question for Ev, not something to narrow in the code.

**The bar, as rows:**
- **The cap scan is a unit row.**
  - The fast form: three charts, among them R1's (1,2,3) chart and the worst of R2's tilted ones, at ε 1e-9, at depths 0.5, 0.9, 1.1, 1.5, 2, 3 and 1e3 bands, in both orders.
  - The slow form: R2's 12 charts plus R1's seven, at the three ε (1e-6, 1e-9, 1e-12), at depths 0.5 to 3000 bands, in both orders.
- **Each slow-form row asserts:**
  - **monotone per chart:** no clear below a refusal in depth;
  - **every cap at 1.1 bands or deeper clears**, and every cap at 0.9 or shallower refuses, typed by its cause (letter C);
  - **free of the count:** the same verdicts at `WITNESS_CELLS` / 4. Report the most cells any clearing cap read before its witness.
- **The 1.02 and 1.05 depths:** report their table. If any chart refuses one at the budget, say so with the cells left live; do not assert them.
- **R1's hole fixture becomes a row:** the search finds the point over the 2 mm hole.
- **The cost table:** the fast and slow forms' times alone, on this tree.

### B. The witness's on-face guard has no row (R1 m2)

R1's mutant forces `on` true in `a_point_clear_of`, so that a station not on the face is taken as a witness. It survives all 45 rows. That guard is soundness: it keeps the face from being cleared by a point that is not on it. Add a row it turns red: an in-band cap whose chart window reaches sphere points past the band from the disc, outside the cap. Then run the mutant and report it red.

### C. Refusals typed and worded by their cause (R1 m6, R2 m2; bilateral)

- **`WitnessCells` and the search's stops.**
  - `WitnessCells` says "searched … over N of its cells, its budget", also where the search ran out of cells under the budget.
  - Running out of cells, with every cell dropped as holding no witness, is the case DESIGN calls "every point of it is decided so": a within-band finding, not a spent budget.
  - Type and word each of the search's stops by what happened: witness found, every cell decided within the band, or budget spent.
  - Where the exhausted case should name a part, as a `Sliver` does, or the face, say which DESIGN clause you read it from.
- **`RunCuts`** says "was cut N times, its budget", also where the reading stopped at the cutter's floor or with nothing left to cut. Word each stop by its cause.
- Update the facade, pncad and the binding census if a variant moves.

### D. The hold of a budget refusal, pinned (R2 m1)

`budget_not_held` survives every live row. R2 and R1 both showed the hold works by forcing every in-band reading to refuse: the crossing rows stay `Crosses`, and with the hold removed all of them go red. No natural fixture reaches it, as your body says. Pin it at the function that combines a held refusal with the walk's finding, with a `#[cfg(test)]` reading that refuses as a stand-in. No production-code switch. Report `budget_not_held` red on it.

### E. The one-disc premise, asserted and varied (R1 m3)

`by_placement`'s one-disc premise is stated but neither asserted nor varied. The mutant "reach read infinite" survives the 45 rows and the slow named-part rows. Add the row R1 names: the `each_run` fixture with `trim_low` 2.0. Then assert the premise where it is used, or say why it cannot be asserted there. Report the mutant red.

### F. Endpoint reads: one home, and a stated reason at each site (R1 m7, R2 m3; bilateral; style)

- Ends are spelled three ways:
  - certified: `geom::cover::{low_end, high_end, least_magnitude}`, used only by `carrier.rs` and `carrier_floor`;
  - bracket: `lo`, `lo_signed`, `hi`, `place` in `part_distance.rs`;
  - NearRun's: `key_lo`, `key_hi`.
- Three sites read uncertified ends beside the helpers that name them:
  - `off_flat` (part_distance.rs:126-132) and `off_level` (:98-100) read `structure_bracket` ends;
  - `off_carrier_along` (:509-517) spells out `least_magnitude`'s ladder inline.
- The two homes disagree in words. `carrier.rs` says a clamped enclosure's ends "are no reading of it"; `lo` says its bracket "still holds the true one".
- Route those three sites through the one home, or state at each site why the bracket end is the sound one there.
- Make the two doc sentences say one thing.
- `ff7cbfaf47` reverted NearRun to keeping `Trv` lows and highs, contrary to the earlier brief's "only certifying". Either certify them, or state the reason at the site (`near_run.rs:713,722`) and in the body.
  - Neither reviewer could build a clamp that hides a value under ε. That is evidence, not the reason.
- Make `low_end` and `high_end` crate-private if no reader outside `geom` remains.

### G. Rows that assert what they say (R2 m6, R2 m7, R1 item 8)

- **`the_controls_are_embedded_whole` asserts nothing below ε 1e-9** for two poses of the L and the notch, nor for either revolved notch. `stood_down` is a print, and its own doc says it "cannot fail". Assert what each pose does below 1e-9: the exact refusal, or the exact verdict. Then remove `stood_down` as the fix, or keep it only as a note beside a real assertion.
- **`names_a_part_in_band` and `refuses_at_the_edge` check the part named is consistent with the topology**, not that it is the part each body is built to give. Assert the intended part's key and side per body.

### H. The fast set (R2 m8)

- **Main's five parity rows** leave the per-PR gate permanently, because of a one-pattern slow-set edit to their file. Narrow the pattern so it selects only the rows you meant. Each row that has to move gets its own line with its measured cost on both trees.
- **The cap-in-band row** reads 7.8–8.4 s alone here (R2) and 7.0 s (R1), against your stated 4.8 s. Re-time it, and say which binary and profile.
- **The closed spine** was moved, not cut: spline faces go to the cells. Leave it in the slow set; the body says why.

### I. Text and rows (R1 m4, R2 m5, R1 m5, R1/R2 notes)

- **The reach-term row's reason is false.** `the-placement-readings-reach-term-…` says the mutant stopped being red on `each_run` because "that fixture's part is read past the band from the whole carrier before placement runs". The fixture calls `by_placement` directly (part_distance ~1194), and no floor is read first.
  - R1 measured the old red: it came from `past_the_band(∞)` reading false and returning `None`.
  - Correct the reason, and drop the citation of `geom::cover::carrier_reach`, which does not exist.
- **Survivor 6 in the body, "one station for the whole part", is an equivalent mutant as defined.** `run` is `None` wherever a piece is not adjacent. The real mutation, the first placement kept for the whole part, is red on `each_run_of_a_part_is_placed_on_its_own`. Re-state the survivor list, and drop the "owed: a two-run body" line.
- **The new P1 row cites DESIGN "near line 1017".** The clause is at 1039. Cite it by clause id, not by line.
- **`RUN_CUTS`' worst-case arithmetic** omits the wholeness search's boundary candidates, each a full part reading before the cells. Add them, or say why they are bounded otherwise.
- **The shallow-pinch row** still carries the false "both designers rejected" sentence beneath its closing line. Strike it.
- **`extent/near_run.rs`:** about 30 items were widened from private to `pub(super)` so that `extent.rs`' test module can reach them. Move the near-run rows into `near_run.rs`'s own test module and narrow what that frees. If a row has to stay in `extent.rs`, say why.

### J. Re-runs on the new head

- every `#[ignore]`d and slow-set row in topo, geom-brep and sweep at ε 1e-9;
- the near-run rows and the cap scan's slow form at 1e-6 and 1e-12;
- the tour at 1e-9 and 1e-12;
- the census.

Every red is compared against main's tree before it is called yours. Re-run your mutant table on the new head, and state which head each line was run on.

## NOT TAKEN

- **A clamp that hides a value under ε** (R1 claim 4, R2 claim 4): neither reviewer found one. F asks for the reasons to be stated, not for a change of method.
- **`past_the_band(+∞)` reads "past"** (R1 claim 4, R2 note). A face whose every cell is `Outside` or `Vacant` now reads `Clear` where it read `Undecided`. Both judge this sound if those placements are. Keep it.
- **`inf_not_past` and "prune dropped" survive.** They are cost fixes only. Both reviewers agree, and nothing is owed.
- **The half turn falls back to the cover rather than being asserted** (R1 item 11, R2 item 11). Both accept the filter. Keep it.

## Report

- Push once, when every letter is done and the gates pass. Push nothing before then without telling me.
- Then report:
  - the new head;
  - per letter, what changed, with `file:line`;
  - for letter A, the cause table, the fix and the scan tables at the three ε, both budgets and the cells-to-witness figures;
  - each mutant's result, on the head named;
  - each gate's result;
  - the re-runs' tables, each red compared on main.
- Write the PR body yourself, in the form of the last one. PATCH it, keeping my footer: the session link in the footer must be mine.
- The same two reviewers then read the delta.
