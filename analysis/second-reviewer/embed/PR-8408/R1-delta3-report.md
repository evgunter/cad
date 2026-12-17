# Delta read 3, PR 8408 `embed/near-run` @ `9e7425bc19` (pass `2910fc0200..9e7425bc19`)

**Verdict: APPROVE.** Every item landed as asked, nothing the pass touched broke in what I ran, and I have no MAJOR and no fix I would hold the merge for. Three notes below. The merge-of-main addendum is not in this report: no merge sha had reached me when I finished.
Probe branch: `embed/near-run-review-e262c5-delta3` (`8786ea8043`, scripts in `review-probes/near-run-delta3/`; mutants `NR_MUT=<name>`). No PR.

## Items
| # | State | Evidence |
|---|---|---|
| 1 within-band row names the face | landed | distinct keys, asked both ways, asserts `a`/`b`, `Face(first)`, `of: First`, `length.1 ≤ band`. Run: M12 at the wholeness arm is red on it; M12 at the part loop is red on five other rows (in-band face, cone face, narrow faces, plane sliver, the engine row) and not on it, as the body says |
| 2 the hold, both ways | landed | run: the hold dropped at the verdict (M26) is red on `a_refusal_the_asks_hold_is_never_lifted_by_the_walk` and six more; `budget_not_held` is red on the crossing row only (both scalars), and the body and the row's doc say so. Crossing row asserts `P`,`T` below 1e-10. `cap_scan_causes`, the tongue probe and `part_stats`: 0 hits |
| 3 `catch_unwind` around the build only | landed (read) | `near_run_bodies/mod.rs:53` wraps `cap(h, frame)` alone; a panic in the search now reaches the row as a panic. I did not re-run the near-pole chart to count its 20 fixture panics |
| 4 the doc and the cells bars | landed | doc at `part_distance.rs:925` names the bound and on-face-before-off-face, and calls the on-face order cost; that matches my mutants. Run: M16 (key zeroed) and M27 (parent's key) are both red on the fast cap row. Determinism: the row passes twice running here, and the code has no source of variation. `e == eps`: the row passes at 1e-9, 1e-6 and 1e-12 with the bars in force (literal and parsed ε are the same `f64`) |
| 5 "1.1", not "1.02" | landed | 1.02 and 1.05 survive only as a printed, unasserted table (`mod.rs:253,302`). I did not run R2's fresh charts |
| 6 fold row renamed | landed (read) | the name and doc now list all three outcomes the match accepts |
| 7 one test hook | landed (read) | `Tally` is a unit struct with empty methods outside tests; `a_point_clear_of` carries no `cfg`. No release build or asm read |
| 8 small items | landed | `low_end`/`high_end` are `pub(crate)` and off the re-export; cost marked beside the reason at `off_level` and `lo`; the clause citation says the naming is this type's shape; the spline row is filed |
| 9 PR body | true where checked | items 1, 2, 4 and the mutant lines I re-ran |
| 10 slit faces alone | landed | main's row is back under main's name, asked of the two slit faces alone, with main's assertions; the whole ring has its own row, each pose held to its own reading. "Built at f64 a hair narrower" is a true reading: `(5e-3 + Kε) − 5e-3` is below `Kε` in `f64` at all three ε (my own arithmetic) |
| 11 module doc | landed (read) | says what each row asks, alone and whole |
| 12 main's bracket keeps a body pin | landed | run: `BandGap` never raised is red on the narrow-faces row, the slit pair row and the turned slab; `BracketBudget` never raised is red on the narrow-faces row. The notch's `P`/`stepR` pins live in the 2500 s row, which I did not run; the correction to "an edge of `S`" I did not verify |
| 13 fast-set bar | landed | below |

## Findings
No MAJOR.
- **NOTE (item 13; cost, not a defect).** The whole slit ring reads 33.0 s alone here (stated 29.8); the slit pair alone 0.18 s. The cost is the part reading at a distance that is `Kε` to within rounding: its low end can never pass the band and its high end never falls inside it, so it cuts to `RUN_CUTS` and refuses `RunCuts`, truthfully. That is the design at a knife edge, and the slow set is the right home. What it shows: the part reading has no stop for a bracket that has stopped narrowing, as main's bracket has ("stalled"). Worth a filed line, not a fix here.
- **NOTE (item 4; row).** `cells_at_1_1` pins measured cell counts with a margin of half a gap, as little as 9 cells on 155 (tilt at 1e-12, tilted1 at 1e-6). They do make the on-face order fail-able, which was the ask. They will also go red on any benign change to a cell's enclosure or halving order; the doc should say a re-measure is the expected response then, so nobody loosens them by hand.
- **NOTE (item 8; band).** The spline-face row says "the count decides where a witness is found late", unmeasured, at P2. By the program's own rule that is the class the last two rounds treated as blocking. It is by inspection and no body reaches it, so P2 may be right; it should say which unit may not land before it is measured (the gate's removal, I would think).
- **NOTE.** `the_turned_notch_whose_rim_is_a_thirtieth_of_a_band_over_its_plate_crosses` still prints SKIPPED and returns below 1e-10. It is main's row and outside this pass.

## Style
- `near_run_bodies/mod.rs:85-104`. A table of nine measured pairs inside a test helper is a measurement with a guard and no stated way to refresh it. likely.
- `part_distance.rs:925-940`. The doc now says what the mutants show, in three bullets, each with the mutant's effect. sure.
- `share_nothing_rows.rs`. Two rows, one per subject, each named for what it asserts; the module doc matches. sure.
- `revolved_notch_bodies/rows.rs:621`. The new hold row first asserts the control is `Embedded` without the stand-in, so it cannot pass on a body that refuses anyway. sure.

## Gates, run by me on `9e7425bc19`
`scripts/run-gates.sh` (`GATE_BASE=cf50f8350f`), `payload-rung-sweep.py --check`, `work.py lint`, rustfmt, clippy `-D warnings`: all pass. Endpoint census: passes. Not run: the doc gate, the fast-set bars script, `check-slow-set-names`.

## Executed vs read
Executed: one gate-profile build with my switches (a first build was killed for memory; I rebuilt at two jobs); 32 rows as baseline, twice; ten mutant runs on them (M12 at both sites, M13, M16, M27, `budget_not_held`, M26, `BandGap` never, `BracketBudget` never); nine of the pass's rows at 1e-6 and at 1e-12; the two slit rows alone for time; the census; the gates above. Read only: the pass's diff in `part_distance.rs`, `clearance.rs`, `geom`, the cap rows, the hold rows, the share-nothing and narrow-faces rows, the fold row, the slow-set edits, the spline row. Not done: R2's fresh charts; the 2500 s notch row; the `cone_fuzz` seed on main (no main tree here); a release build; the merge addendum; the hosted run (yours).
Wall clock: about 30 minutes. Tokens: not shown.
