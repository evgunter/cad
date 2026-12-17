DELTA READ 3 (R2): PR 8408 @ 9e7425bc19. Probe branch `embed/near-run-review-d26f49-delta3` @ 5efd31c8b6 (env switches m12a, m12b, m26, key_dropped and bracket_never at their `nrr_mutant` sites).
## Verdict: APPROVE
Every item landed. The mutants go red where the body says, and every gate I ran passes on a clean worktree. Nothing below blocks. The merge addendum is pending: I have no merge sha yet and will read it when sent.
## Items
| # | State |
|---|---|
| 1 | **Landed (run).** m12a (the wholeness arm, `ask`'s `WithinBand` → clear) is red on `a_face_wholly_within_the_band_of_the_other_refuses_naming_it`. m12b (the part loop, `InBand` → clear) is not red on that row, which has no parts, but is red on 4 others: the engine-names L pair at both scalars, the whole slit ring, and narrow_faces. So M12 is red at both sites, on different rows. |
| 2 | **Landed (run).** M26 (verdict `held.or(..)` dropped, at the `clearance.rs` site you named) is red on `a_refusal_the_asks_hold_is_never_lifted_by_the_walk` at both scalars, and on 4 more rows. The crossing row runs at every ε with no print skip. `budget_not_held` pinning only the crossing side is stated, both in the body (line 57 and mutant row 25) and in the row doc. `cap_scan_causes`, `part_stats` and the tongue probe are gone. |
| 3 | **Landed (read).** `asks_if_built` catches `cap(h, frame)` only, and `asks_on` runs outside the catch, so a search panic fails the row. Last round's near-pole panics were all at `test_support_fixtures.rs:466` (the fixture's pcurve certify). |
| 4 | **Landed (run).** My `key_dropped` is red on `a_cap_past_the_band_clears_and_one_within_it_refuses_on_three_charts`. The doc at `a_point_clear_of` names the bound and the on-face-first order, matching what my mutants showed. Determinism: two baseline runs, both green, with the bars asserted. By the code: one thread, f64 keys, list order, no time or randomness. `cells_at_1_1` matches `e == eps` against `Tol::witness().eps()`, which parses `CAD_TOLERANCE_EPS` exactly, so 1e-6, 1e-9 and 1e-12 each hit their row. Any other ε is unbarred by design, as the doc says. R1's M16/M27 was not run. |
| 5 | **Landed (read).** "1.02" survives only as the scan's printed table, "not asserted: a cap there…". I did not re-run my fresh charts. |
| 6 | **Landed (read).** The fold row is renamed `…_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds`, and its three accepted arms match the name. |
| 7 | **Landed (read).** `a_point_clear_of` has no `cfg`. Outside tests, `Tally` is a unit struct with empty methods, which I take as zero cost when inlined; I ran no `cargo asm`. |
| 8 | **Landed (read).** `low_end`/`high_end` are `pub(crate)`. The `off_level` cost line is marked "is cost". The clause citation says the `Sliver` shape is the module's. The P2 spline row is filed. |
| 9 | **Landed in part.** The accounts I checked are true. I spot-read items 1–4, 8, 10 and 12, not every `file:line`. |
| 10 | **Landed, with a NOTE.** `a_slit_ring_reads_its_slit_by_one_bracket_per_pair` is main's subject, asked of the two slit faces alone, and goes red under my `bracket_never` (in-walk `BandGap`/`BracketBudget` never raised). See NOTE n1 on the K·ε rows. |
| 11 | **Landed (read).** |
| 12 | **Landed (run for the dip).** `bracket_never` is red on narrow_faces (dip walls), the slit pair, the whole slit ring, and main's turned-slab row. So main's bracket again fails rows when it regresses. Not run: the notch `P`/`stepR` pin, which sits inside the 2500 s in-band row. The "edge of `S`" correction is read only. |
| 13 | **Landed.** Not a defect: a slit exactly K·ε wide puts the part reading's distance exactly on the band's edge, where it can decide neither past the band nor within it, so it runs to `RUN_CUTS` (`RunCuts`, typed). That is the design's cost at an undecidable edge, and the slow-set line states it. I did not run the fast-set bars (no hosted timings here). |
## Mutants spot-checked
- m12a and m12b at the two M12 sites (item 1).
- M26 (item 2).
- `key_dropped`, my M16 variant (item 4).
- My `bracket_never` (item 12).
All red as stated. I did not re-run M13/M17/M23–M25/M27–M30, nor the survivors.
## MINOR
None.
## NOTE
- **n1. The K·ε slit rows pin each pose's reading at a width exactly on the band's edge.** Built at f64 the bracket is "wholly in the band" (the slit rounds a hair narrower); elsewhere it is "across the edge" or `RunCuts`. That split follows from rounding, not geometry, so the per-pose arms are fitted to today's arithmetic, and a harmless rounding change will turn them red. Reading K·ε·(1 ± a few ulps), or one arm accepting either reading, would pin the property instead. Main's original row had the same edge, but fewer arms.
- n2. I did not spot-check `cone_fuzz` seed `0xbd80f3d7a03afad2` on main: there was no main build this round.
## Gates (clean worktree of 9e7425bc19)
Pass:
- `run-gates.sh` (`GATE_BASE=cf50f8350f`);
- `payload-rung-sweep --check`;
- rustfmt;
- `work.py lint`;
- clippy (ws, all-targets, all-features);
- the doc gate;
- the census (clearance 61/19).
Not run: `check-fast-set-times.py` and `check-slow-set-names` (they need hosted artefacts or a whole-workspace listing).
## Style
- `share_nothing_rows`' pose-split arms at K·ε read as fitted outputs (n1). likely.
- The `witness_stats::Search`-as-`Tally` alias swaps a type by cfg; it is clean, but production and test now compile different counter types at one call site. unsure.
## Executed vs read
- Executed:
  - the head build;
  - 22 rows, twice, both green;
  - 5 mutants;
  - on a clean worktree: the gates, payload check, fmt, `work.py lint`, clippy, doc gate and census.
- Read only: items 3, 5–9, 11, 13, the notch pin, and the re-run tables.
- Wall clock about 1 h (11:44–12:46Z). No token figure is shown to me.
