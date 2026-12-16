DELTA REVIEW 2 (R2): PR 8408 `embed/near-run` @ e921a69dc6 (main ce76702ed2 merged). Probe branch `embed/near-run-review-d26f49-delta2` @ 8a40cb1127: env-switched mutants (`NRR_MUT=<name>` at each `nrr_mutant("…")` site, plus `budget_not_held` in clearance.rs) and a fresh-chart scan row, `cap_rows::review_probe_cap_scan_fresh_charts_and_budgets`. It reads 20 new tilted charts × 12 depths, both orders, at the budget /4 and ×1, and ×16 wherever a cap past the band refuses.
- **Merge addendum still owed.** No merge of main had landed on embed/near-run by 23:40Z. I will read its conflict resolutions when you send the sha.
- **PR body is stale.** It still describes ec90ea2147 (mutant table, "budget not held survives"). I read the brief's account of the pass instead.
## Verdict: APPROVE-WITH-FIXES
- Letter A holds when I run it. No count moved a verdict on any chart, depth or ε I built, and nothing I built or mutated clears a face that should refuse.
- What is left is rows, text and the stale body. No soundness or count defect remains.
## MAJOR
None.
## MINOR
- **m1. "Every cap 1.02 bands deep or deeper clears" is false on charts the author's scan does not hold.** The count is not involved: each refusal holds identically at /4, ×1 and ×16, so these are refusals at the band's scale, which letter A's bar allows. They are:
  - ε 1e-9: fresh3, fresh7, fresh11 and fresh16 refuse `WitnessCells` at 1.01 and 1.02 bands.
  - ε 1e-12: fresh15 does the same at 1.01 and 1.02.
  - ε 1e-6: fresh6 also refuses at 1.05.
  Every chart clears from 1.1 bands. The row asserts from 1.1, so it is true. The body's sentence and any text quoting "1.02" overstate.
- **m2. The cap scan's `asks_if_built` wraps the asks themselves in `catch_unwind`.**
  - At 1e-6 the nearpole chart is genuinely unbuilt. All 20 panics there are at `test_support_fixtures.rs:466`, a pcurve `MapResidual` certify, which is the fixture's limit and hides no verdict.
  - But an ask that panicked (a kernel defect, or `station_region`'s `unreachable!`) would be printed as "not built" and skipped, and the row would stay green.
  - The catch should cover the fixture build only.
- **m3. The new within-band row (`e921a69dc6`) asserts the variant only.** M12 (`within_as_clear`) is red on it, as claimed. But the fixture gives both faces `FaceKey::default()`, and the row asserts `StrangerPart::Face(_)` with `length.1 ≤ band`. It does not assert which face, nor `of`, so "naming it" is half pinned.
- **m4. My `key_dropped` mutant is red on the fast cap row.** It orders on-face cells as off-face ones, dropping the on-face floor key. The pole cap at 1.1 bands then refuses `WitnessCells 4096`.
  - So the floor key is what keeps the budget from deciding, and is not cost-only.
  - If the author's M16 is a different drop that survives, it is a weaker mutant. A row on cells read (the scan prints at most 146–305) would make it red.
- **m5. `a_proved_crossing_outranks_a_refusal_the_asks_hold` stands down at ε < 1e-10 with a `println!` "SKIPPED"** and asserts nothing there. That is the print-only skip letter G removed elsewhere.
  - The hold is pinned in one direction only: crossing over a held refusal. No row asserts that a clear body under the stand-in stays refused rather than certified. I showed that direction last round with `force_undecided`.
- **m6. The sweep fold row's name is behind its assertion.** `the_carvetail_fold_is_refused_at_its_seam_or_the_pair_budget_and_never_holds` now also accepts `Sliver{near}` with `length.1 < ε`, before the walk.
  - That is sound: the walk's `Crosses` would still outrank a held refusal, and the arm only widens the refusals it accepts, never `Embedded`.
  - But the name says "at its seam or the pair budget".
## NOTE
- Survivors (my runs plus reading):
  - **M5, quarter-reach dropped:** equivalent. With reach/4 under the band, L < band, pieces between L and the band split to the floor and return `None`, which falls back to the cells. Only the cost moves.
  - **M7, plane part unread:** a missing row, filed P2 by the author. The arm is reached wherever placement returns `None` (a station on the trim reads `OnEdge`, a posed window, `PLACEMENT_PIECES`). A row should give a planar part whose placement station lands within the band of the face's trim, and assert its clear or in-band verdict.
  - **M14, `band_stop`:** survives my core rows. Cost-only for any face whose past-the-band region is wider than the band; a row would need such a region narrower than the band. Unproven, and no fixture builds one.
  - **M18, `floor_first_dropped`:** survives the core rows. Cost-only: each pair's low still takes the piece floor.
- My two mutants aimed at claim 2:
  - `foot_unchecked` (the foot bound without its Inside check) is red on the hole row and the fast cap row;
  - `toward_flipped` (off-face cells farthest from the boundary first) survives the fast rows: cost-only on what they build.
- Counters: `witness_stats`, `part_stats`, the `Pieces` drop and `ask_stand_in` are all `#[cfg(test)]`. Production keeps only no-op `count!`/`stop!` arms (`stop!` evaluates `live.len()`). No production counter, allocation or branch.
## Claim 1
| Item | State |
|---|---|
| A, wholeness count | **Fixed (run).** Over the author's 17 charts (my run: 1e-9 passes in 257 s; 1e-6 passes, nearpole unbuilt) and my 20 fresh charts at 1e-9, 1e-12 and 1e-6, at /4, ×1 and ×16 (×16 wherever a cap past the band refused), no verdict moves with the budget. Monotone per chart; ≥1.1 bands clears everywhere; ≤0.95 refuses `WitnessCells` everywhere. Clearing soundness by construction: a witness must be `Inside` or door-placed `In` and read `Clear`, and the foot bound only prunes, so it can only refuse. |
| B, on-face guard | **Fixed (run).** `on_forced` is red on `a_point_off_the_cap_is_no_witness_for_it` and the fast cap row. |
| C, refusals by cause | **Fixed.** Found; `WithinBand` gives `Sliver{near: StrangerPart::Face}` with a lo/hi bracket that is a true lower and upper bound; `WitnessFloor`; `WitnessCells` ("with cells still live that may hold one"); `RunCuts`/`RunFloor`. The DESIGN clause read is "a face refuses as within the band only where every point of it is decided so". It mandates the refusal, not the naming; the naming is the author's reading and harmless. In-band caps still end `WitnessCells` (cells live near the rim), as the wording says. |
| D, hold pinned | **Fixed (run).** `budget_not_held` is red on `a_proved_crossing_outranks…` at both scalars. The stand-in is a `#[cfg(test)]` line at the call site, with no production switch (m5). |
| E, one-disc premise | **Fixed (run).** `reach_inf` is red on `each_run…` (trim_low 2.0). The premise is not asserted, and the site says why (it holds by `l`'s construction). |
| F, endpoint reads | **Fixed.** `off_level`/`off_flat` keep bracket ends, each with its reason at the site: a difference of distances, an affine form. Both reasons are true of the value read. The carrier.rs doc now states the same exception that `lo` relies on. NearRun's Trv lows are reasoned at `pair`. |
| G, rows | **Fixed.** The controls assert every pose at every ε, with plane builds asserted; `stood_down` is gone from the row. `names_a_part_in_band` asserts the intended part by corner names and face per body (`L_IN_BAND` …). |
| H, fast set | **Fixed in part.** Main's five parity rows are back under main's own entries; the diff no longer moves them. The clear tongue (0.40/0.71 s against main 0.046/0.071) and the carvetail loft moved to the slow set, with stated costs. I did not re-time them or run the fast-set bars (below). |
| I, text | **Fixed** as far as I read: reach row reason, survivor 6, clause id, RUN_CUTS. The body is not (stale). |
| J, re-runs | **Not checked.** The author's tables are not in the body yet. I spot-checked no topo/sweep reds on main (no main build this round). |
| R2 m6 (controls skip) | **Fixed** (G). |
| R2 census (m4) | **Holds as claimed.** Head and main ce76702ed2 differ from main's pin identically: `injective.rs` reads 421/176 against 417/176. `clearance.rs` matches 58/15, and no other file moves. It is main's drift. |
## Claims 2–9
- **2:** Fixed as above. No count decides, and no clearance is wrong. Foot bound at a singular point: `stands_within` returns ∞ on `singular`, so it can only weaken pruning. Point door: the guard is pinned (B). A carrier floor past the band with the boundary dipping in is impossible: the boundary lies on the carrier.
- **3:** See NOTE.
- **4:** See C and D.
- **5:** See F.
- **6:** See m6.
- **7:** See B, E and G. I did not re-read each I text line by line beyond the four named.
- **8:**
  - H as above.
  - The clear tongue: I read the cost and its reason (the asks read 14 parts and one spends) but did not re-time it.
  - Not run: the fast-set bars (hosted junit and timings needed) and `check-slow-set-names` (needs a whole-workspace nextest listing).
- **9:** All pass on a clean worktree of e921a69dc6: `run-gates.sh` (GATE_BASE ce76702ed2), `payload-rung-sweep --check`, rustfmt, `work.py lint`, clippy (ws, all-targets, all-features) and the doc gate. The census is main's red, as stated.
## Style
Exercised: Q2, Q3, Q5, Q6.
- `part_distance.rs` `a_point_clear_of` doc: it says what orders the search (the station's carrier floor, then off-face cells by nearness to the boundary) and what prunes it (`stands_within`). It does not say why that order keeps a count from deciding; that rests on the scan rows. likely.
- `a_point_clear_of`: about 15 `#[cfg(test)]` blocks and two macro pairs interleave the production search. The counters are test-only but read through every line. Q7. likely.
- `off_level`/`off_flat` reasons: one is a reason (the value is a difference of distances). The other part of the comment, "reading them as none spends the turned bracket's cuts", is a cost argument, not a soundness one. likely.
- `cap_rows::asks_if_built`'s catch spans the asks (m2). sure.
- The within-band row's name, "refuses naming it", against an assertion of the variant only (m3). sure.
- The fold row's name against its arms (m6). sure.
## Rubric
- Idiom/structure: 3. Clear stops and types, but heavy cfg(test) interleaving in production search code.
- Test quality: 4. The scan rows are free of the count; mutants for B, D, E and M12 are red. Gaps: m2, m3, m5.
- Doc/comment honesty: 3. The code docs are true. The PR body is stale, and "1.02" overstates.
## Executed vs read
- Executed:
  - a gate-profile build of the head at 2 jobs (3 jobs was OOM-killed again);
  - 26 core rows green;
  - 11 mutants (B, D, E, M12, M14, M16 variant, M18, plus my `foot_unchecked` and `toward_flipped`);
  - the author's scan at 1e-9 and 1e-6;
  - my fresh-chart scan at 3 ε;
  - the census on head and on main;
  - on a clean worktree: the gates, payload check, fmt, `work.py lint`, clippy and the doc gate.
- Read only: H/J's tables, the clear tongue's cost, and the 11/40 reds.
- Wall clock: about 3 h 15 min (20:25–23:40Z). No token figure is shown to me.
