DELTA REVIEW (R2) — PR 8408 `embed/near-run` @ ec90ea2147 (base main 00bf4c5b75). New probe branch `embed/near-run-review-d26f49-delta` @ a3fcbafc81. It carries env-switched mutants (`NRR_MUT=&lt;name&gt;`, each defined at its `mutant("…")` site), a witness-budget knob (`NRR_WITNESS_CELLS`) and the row `near_run_bodies::cap_rows::review_probe_cap_scan`.
## Verdict: NOT-MERGEABLE-AS-IS
The fix pass closed most of my first report. The gates are green on the head, except the endpoint census, which main fails the same way. The hold works, and the refusals are typed. One MAJOR remains, and it is the very defect item 2 was meant to remove.
## MAJOR
**X1. The witness budget still decides a verdict on a face with a point past the band, and the verdict depends on the chart.** DEMONSTRATED. Class: code, plus a test gap (the cap table pins only the two charts that pass).
- The probe takes the unit's own cap fixture (`sphere_cap_framed`, through `asks_of`, disc first and cap first). It reads the same cap under 12 sphere charts: the two pinned, plus 10 tilted frames from a fixed seed. Depths run 0.5 to 3000 bands.
- Every cap deeper than 1 band has a point past the band from its disc: the pole stands h from it.
- **ε 1e-9, budget 4096:**
  - Six caps refuse `Budget{WitnessCells 4096}`: tilted 1 at 1.5 and 1.7 bands, tilted 6 at 1.15, 1.2 and 1.3, and tilted 8 at 2.
  - Depth is not monotone. Tilted 1 clears at 1.1–1.3, refuses at 1.5–1.7, and clears again at 2.
- **The count decides.** Re-run at `NRR_WITNESS_CELLS=65536`, tilted 1 at 1.5/1.7 and tilted 8 at 2 read clear. At 1024, tilted 1 at 1.3 and tilted 6 at 2 refuse as well.
  - So `WITNESS_CELLS`, a count chosen ahead of the decision, turns a face 1.5–2 bands clear from cleared to refused. That is the program's rule broken.
- **Not the count only.** Tilted 6 at 1.15–1.3 still refuses at 65536. So the search order, or its stop at the band's scale, also refuses valid caps.
- **ε 1e-6:** tilted 0 refuses at 1.5/1.7 and tilted 3 at 1.05.
- **ε 1e-12:**
  - tilted 2 and tilted 4 refuse at every depth to 1.5;
  - tilted 1 refuses at 1.3–1.7;
  - tilted 0 and tilted 7 refuse at 2;
  - **tilted 8 refuses at 2.5 and 3 bands.**
- The pinned `a_cap_with_a_point_past_the_band_is_found_clear_at_every_depth_and_chart` passes only because its two charts are the ones that work. "At every … chart" is false.
- Run: `NRR_WITNESS_CELLS=&lt;n&gt; CAD_TOLERANCE_EPS=&lt;e&gt; cargo nextest run … -E 'test(=near_run_bodies::cap_rows::review_probe_cap_scan)'`. It prints one line per chart.
## MINOR
- **m1. The hold of an ask's budget refusal is pinned by no live row.** By my own run, `budget_not_held` survives (34/34 green). It goes red only under my forced-fixture probe `force_undecided`, which makes every part read `Undecided`:
  - With the hold, the 10 crossing rows still read `Crosses`, and the controls refuse rather than certify. The hold works both ways.
  - With `budget_not_held` added, all 10 crossing rows go red.
  - No row pins this today.
- **m2. A wholeness refusal that searched nothing to the budget still says it spent the budget.** `WitnessCells`' Display and doc say "searched … over {4096} of its cells, its budget". `a_point_clear_of` also returns false with no cell left. The cap in the band ends that way, by pruning, under the budget. Per DESIGN that is the case "every point of it is decided so", a within-band finding, and it is still typed and worded as a spent budget.
  - `RunCuts` ("cut N times, its budget") is likewise also returned at the cutter's floor, before any budget is spent.
- **m3. Item 9 is fixed only in part.**
  - One home exists: `geom::cover::{low_end, high_end, least_magnitude}` certify, but only `carrier_floor` and `carrier.rs` use them.
  - `off_flat` (part_distance:126-132) and `off_level` (:98-100) still read the uncertified `structure_bracket` ends through `lo_signed`/`hi`. `off_carrier_along` re-spells the magnitude ladder inline (:509-517).
  - ff7cbfaf47 then reverted NearRun to keeping `Trv` lows and highs (`structure_bracket`, near_run.rs:713,722), contrary to 48997a782e and to the brief's "NearRun keeping only certifying lows and highs".
  - The reason is given once, at `lo` and at `pair`, not at each site.
  - I found no wrong value: I tried to build a clamp hiding a value under ε and could not. The census is still blind to these reads, as before.
- **m4. The census is red on the frozen head, and on main identically apart from the unit's own +1/+1.**
  - Head: clearance.rs 58/15, injective.rs 393/152, and separation.rs 4/4 unrostered.
  - Main 00bf4c5b75: clearance.rs 57/14, injective and separation the same.
  - It is main's red, under `work/green/main-red-the-endpoint-census-…`. The unit's clearance pin (64/21) is therefore stale against main's drift and needs re-setting at the next merge.
- **m5. The reach-term row's re-measure reason is false.** `the-placement-readings-reach-term-…` says the mutant survives because "that fixture's part is read past the band from the whole carrier before placement runs". But `each_run_of_a_part_is_placed_on_its_own` calls `by_placement` directly (part_distance ~1194), which reads no floor first.
- **m6. The controls row still asserts nothing at ε &lt; 1e-9 for two poses of the L and notch, nor for either revolved notch.** `stood_down` is a print. Its own doc says it "cannot fail" and that gating jobs discard the line. Loud only locally. The program rule is "asserted, never skipped".
- **m7. `refuses_at_the_edge` = `names_a_part_in_band(…, 0.0, …)`** checks that the named part is consistent with the topology: on its face, off the shared cell, shared on both faces, under the band. It does not check that it is the part each body is built to give. That is item 8's "the refusal each body is built to give", fixed in part.
- **m8. The closed spine was moved, not cut.** 0.88 s against 0.10 s on main (my run: 1.19/1.42 s alone). It sits on spline faces, which placement cannot read.
  - The five parity rows of main's leave the per-PR gate permanently because of a one-pattern edit to their file.
  - The cap-in-band row runs 7.8–8.4 s alone here against a stated 4.8 s.
## NOTE
- `past_the_band(+∞)` now reads "past". With no live pair and no high end, `distance_to_face` therefore returns `Clear` where it used to return `Undecided`. That is reachable only when every cell is `Outside`/`Vacant`, which is sound if those are.
- The `inf_not_past` mutant (the fix reverted) survives the core rows. It is a cost fix only.
- The new P1 row cites DESIGN "near line 1017". The clause is at line 1039 on the head.
- The `RUN_CUTS` doc's worst case omits the wholeness search's boundary candidates, each of which is a full part reading before the cells.
## Claim 1 (my first report, and items 1–11)
| Item | State |
|---|---|
| R2 M1 / item 1, gates | Fixed. Payload rung, rustfmt, clippy (ws, all-targets, all-features), doc gate and `run-gates.sh` (GATE_BASE 00bf4c5b75) all pass, which I ran. Census: m4. Fin crown 0.59/0.75 s alone, under its bar. Closed spine moved, not cut (m8). |
| R2 M2 / item 3, third distance | Fixed. A P1 row quotes the clause, names both waiters and the second shape, and makes no false claim I could find (its line number is off). The shallow-pinch row is closed as superseded. |
| R2 M3 / item 10, stale rows | Fixed, except the reach row's reason (m5). Lever rows and the curved-edge row closed; the arc row re-measured; the station, reach and cutter rows banded P2/P3/P3; the unit row's last section rewritten. |
| R2 m1 / item 4, refusals typed | Fixed in part. `WitnessCells` exists and the `RunCuts`/`Sliver`/`NearPart`/shell texts are reworded; m2 remains. |
| R2 m2, under-ε named as band | Fixed. `Sliver{near}` now reads "does not decide past its band". |
| R2 m3 / item 5, budget held | Fixed, and run. The hold works both ways (m1), but no live row pins it. |
| R2 m4 / item 6, fast named refusal | Fixed. `the_engine_names_a_part_in_the_band_of_the_ls_pair` runs in 0.016 s and the forced-undecided mutant turns it red. The end-to-end budget row was not built; the author says no fixture reaches one. |
| R2 m5 / item 7, controls | Fixed in part (m6). |
| R2 m6 / item 9, endpoint reads | Fixed in part (m3). |
| R2 m7, RUN_CUTS silent stops | Fixed by stating them at the constant (arithmetic: NOTE). |
| R2 claim 13 / item 2, witness count | **Not fixed (X1).** The 7 samples and `WITNESS_HALVINGS` are gone, as I checked. `old_count` and my `param_side` are red at 1e-9 and 1e-6 on the cap table. |
| Item 8, rows pin | Fixed in part (m7). `each_run` is still the only pin of placement's `Out` that I ran. |
| Item 11, small things | Fixed. Skips are loud: `PoisonEnclosure`, `RunPart::Unread`, `SharedCell::Face`. The halvers are one, the probe and the alias are gone, and `piece_of`'s floors are stated. The half turn falls back to the cover rather than being asserted. The one-disc premise is stated, not varied. Visibility of the moved internals is widened to `pub(super)` throughout. |
## Claims 2–10
- **2:** X1. Monotone in depth: no. Count-free: no.
- **3:** The texts are true except m2. Arithmetic: NOTE. Stop frequencies: I did not re-count, and the author's table stands unchecked. The hold is demonstrated (m1). The separating case is my `force_undecided` probe: crossings stay `Crosses` and certification never lifts the held refusal.
- **4:** No clearance that should refuse found.
  - `floor_first_x4` (the whole-carrier floor read four times too far) is red on the sliver rows at both scalars and on the cap in the band.
  - A plane's carrier cannot be far while its boundary dips into the band: the boundary lies on the carrier.
  - For Trv brackets, every clamped value I traced is a norm, a square root of a sum of squares, or `w2−h²` clamped at 0.
- **5:** m3, m4.
- **6:** Rows as in the table. The new unit row is good. `names_a_part_in_band` pins part, side and shared cell by topology, but not the intended part (m7).
- **7:** Move faithful. A comment-stripped diff of the code ca3541dea4 removed from extent.rs against the new `extent/near_run.rs` shows only:
  - visibility changes (internals widened to `pub(super)`, test state narrowed to `cfg(test)`);
  - `NEAR_RUN_START_HALVINGS` made non-public;
  - the half-turn filter at `piece()`.
  After the move, `low()` returns a length and NearRun keeps Trv readings (ff7cbfaf47).
- **8:** Costs are near the stated ones apart from the cap-in-band row (m8). I did not run the 1e-12 `pair_section` rows.
- **9:** My mutants on the head (core = the unit's fast and medium rows; plus the sweep crossing rows where marked):
  - `old_count`: 1 red at 1e-9, and 1 red at 1e-6.
  - `param_side` (halve across the parameter side, aimed at claim 2): 1 red (the cap table).
  - `floor_first_x4` (aimed at claim 4): 3 red.
  - `inf_not_past`: survives (NOTE).
  - `budget_not_held`: survives (m1).
  - `force_undecided`: 17 red (topo), 0 red (crossings).
  - `force_undecided` plus `budget_not_held`: 27 red, all 10 crossing rows included.
  - I did not spot-check a widened survivor on whole topo.
- **10:** All green but the census (m4). I did not run `check-fast-set-times.py` or `check-slow-set-names.py`: they need the hosted timing and listing artefacts or a whole-workspace build.
## Style
Exercised: Q1, Q2, Q3, Q5, Q6.
- `part_distance.rs:194-232` against `geom/src/cover/carrier.rs:26-47` and `extent/near_run.rs:331-337`: ends are read three ways. Certified (`low_end`/`high_end`), bracket (`lo`/`lo_signed`/`hi`/`place`) and NearRun's (`key_lo`/`key_hi`). There is no single spelling, and the "one home" holds two of the sites. sure.
- `part_distance.rs:509-517` (`off_carrier_along`) and `:126-132` (`off_flat`) re-spell `least_magnitude`'s ladder beside the door that names it. sure.
- `CellBudget::WitnessCells`: at the call site it reads as a spent budget even where the search ran out of cells (m2). likely.
- `extent/near_run.rs`: one subject, and the docs match the code. But about 30 items went from private to `pub(super)` so `extent.rs`' tests can reach them; the module's surface is set by its old tests' home. likely.
- `cap_rows::a_cap_with_a_point_past_the_band_is_found_clear_at_every_depth_and_chart` asserts less than its name: two charts, not every chart (X1). sure.
- `the_controls_are_embedded_whole` asserts less than its name below 1e-9 (m6). sure.
- `stood_down` used as the control-pose fix when its own doc says it cannot fail: a comment doing a test's work (Q2). likely.
## Rubric
- Idiom/structure: 3. The refusals are typed by cause and the skips fail loud, but there are three ends-spellings and widened internals.
- Test quality: 3. Mutants are well stated, and there are good fast engine and cap rows. The cap table's charts are cherry-picked by omission, and no live pin holds the budget hold.
- Doc/comment honesty: 3. Docs are mostly true now. The `WitnessCells` text, the reach row's reason and "every chart" are not.
## Executed vs read
- Executed:
  - the head build (gate env at 2 jobs: 3 jobs was OOM-killed twice);
  - the unit's rows (22 green);
  - the cap scan at 3 ε and 3 budgets;
  - 9 mutant runs;
  - single-thread timings of 6 rows;
  - on a clean worktree of ec90ea2147: `run-gates.sh`, `payload-rung-sweep --check`, rustfmt, clippy and the doc gate;
  - the census on the head and on main;
  - a moved-code diff.
- Read only:
  - the stop-frequency table;
  - the tour and whole-suite tables;
  - the 1e-12 `pair_section` claim;
  - the sweep-wide survivors.
- I withdraw my first report's 0.07 s fin crown: it reads 0.59–0.75 s alone on this head, as the author measured.
- Wall clock: about 1 h 25 min (17:25–18:50Z). No token figure is shown to me.
