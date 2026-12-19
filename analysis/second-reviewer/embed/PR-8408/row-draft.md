# PR 8408 — EMBED, `near-run`

- **protocol:** `f8f4ecb124`
- **unit:** EMBED, `the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`, re-aimed by Ev's ruling on PR 8452 (2026-12-06): each boundary part that does not meet what two faces share is asked its least distance to the other face, and a face with no such part the distance of its farthest point, before the walk; main's gate stays. PR 8408 (`embed/near-run`, against `main`).
- **letter / tier:** H, DUAL, a concurrent pair. Logged before the draw on the unit's row ("A new reading that both clears and refuses on the verdict path, whose soundness is not believed by reading it") and in `work/embed/log.md`'s entry of 2026-12-05 18:21Z, which puts the unit's reviews under this protocol.
- **draw:** byte **190** → arm **FO** (2026-12-14T01:20Z; `analysis/second-reviewer/embed-near-run`)
- **frozen heads:** first review `1c3d2264e3d16dfcc62390b723a95c962a4d32d0` (base main `3f4a1d915d`); delta round `ec90ea2147259059cc2d54c7cbd9b9bdc84f9939`; delta round 2 `e921a69dc6a8a9025b55ea2189a35800a18c2622`; delta read 3 `9e7425bc19de5d3957303ddc18a025fc4af75e9b`.
- **agents:**
  - implementer: two lanes. Begun 2026-11-30 under the retired protocol by a Fable 5.2 lane (`claude-fable-5-2`), which handed over on 2026-12-06. From 2026-12-06, one Opus 5.5 session, which also made every fix pass and both merges of main during review: configured `claude-opus-5-5` (the analysis file records it as configured `opus`), served `claude-opus-5-5` (`get_session`, read 2026-12-14 01:20Z).
  - R1: Fable 5.2 (`claude-fable-5-2`), configured and last served; one session for every round.
  - R2: Opus 5.5 (`claude-opus-5-5`), configured and last served; one session for every round.
  - blind coder: a subagent of the orchestrator's session, dispatched 2026-12-14 03:42Z; model not read.
  - orchestrator: Opus 5.5 (configured `claude-opus-5-5`).

## Quality of the implementation

| | R1 | R2 |
|---|---|---|
| verdict, first review | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| MAJOR / MINOR / NOTE | 3 / 7 / 16 (one note per claim; +9 style) | 3 / 7 / 2 (+16 claim notes, +12 style) |
| executed | yes: 28 mutants over 34 rows, four probes (thin caps at two charts, seams and null edges, 9,354 floors at singular sets), the cap rows and the old count at three ε, a 785-row differential of the head against the asks switched off, the census, the payload-rung sweep, the hosted run | yes: 25 mutants over 25 to 34 rows, a floor probe, the old count at three ε, a main worktree build, timings of six rows on both trees, five base reds on both trees, the census, the payload-rung sweep, the hosted run's jobs and step logs |
| idiom / structure | 3 | 3 |
| test quality | 3 | 3 |
| doc / comment honesty | 2 | 2 |

- **The first reviews' MAJORs.**
  - R1 M1, DEMONSTRATED (red hosted rows, run 49191041831): the hosted gate is red on the frozen head (the payload-rung sweep on `StrangerPart`, after which rustfmt, clippy and rustdoc were skipped; the fast-set time bars on 11 rows; the slow set dead on a runner shutdown), and the PR body says the gates are green.
  - R1 M2, DEMONSTRATED (a probe on the unit's cap fixture, ε 1e-9): the wholeness ask refuses valid faces at `WITNESS_CELLS`. At the pole, caps 1.2 to 100 bands deep refuse `Budget{RunCuts 4096}`; across the seam, 2 and 30 refuse while 1.2, 3, 5, 10 and 100 clear; the edge sample count (2 / 8 / 64) turns the seam caps from refuse to clear.
  - R1 M3, BY-INSPECTION: `[topology.tiers]` asks three distances and the unit builds two; the third, "the rest of an edge that meets what they share", is unbuilt and undisclosed.
  - R2 M1, DEMONSTRATED (the hosted rows and a local repro): the same red gate.
  - R2 M2, BY-INSPECTION: the same third distance, unbuilt and scheduled by no row; the shallow-pinch row that names it is stale.
  - R2 M3, DEMONSTRATED by grep (zero hits): rows filed or edited by the diff assert code that is not on the head.
- **Severity divergences** (the blind coding's six of 28 bilateral findings):
  - the old-count mutant survives at ε 1e-6: R1 inside M2, R2 a NOTE in passing;
  - rows describing code that is gone: R1 m7 (MINOR), R2 M3 (MAJOR);
  - the stale survivor claims: R1 m6 (MINOR), R2 inside M3 (MAJOR);
  - fixed counts that stop silently and refuse under `RUN_CUTS`' name: R1 a claim note and a style bullet, R2 m7 (MINOR);
  - the control poses skipped: R1 a claim note, R2 m5 (MINOR);
  - lever-era docs: R1 m1 at `NearPart` (MINOR) and NOTE elsewhere, R2 NOTE.

  Three cross the MAJOR line: the old count, the gone-code rows and the stale survivors.
- **Rubric evidence, one line each.** Idiom: R1, a careful reading in two oversized files that keep the retired lever's names; R2, duplicated helpers, five floor spellings and `NearRun` homed in the lever-extent module. Tests: R1, every mutant but the dead one goes red, the named refusal is pinned in the slow set only and the cap rows sample the passing depths; R2, 23 of 25 mutants red, no fast body pin of a named refusal, skipped control poses, placement's `Out` pinned only by a fake door. Honesty: R1, the refusal texts, `NearRun`'s docs, six rows and the PR's gate and survivor claims do not match the head; R2, lever-era docs on `NearRun`, `RunFrom`, `RunPart` and `RunCuts`, six stale rows (one P1), and "the gates are green".
- **Spec deviations.** Reported by the author: main's gate left in; placement's margin (the box bound) unchanged; six survivors. SILENT, both: the third distance. SILENT, R1: wholeness refuses a face with clear points (M2); an ask's budget refusal skips the walk (m4). SILENT, R2: wholeness refuses as `Budget` where DESIGN lets a face refuse only where every point of it is decided within the band (m1); the control poses skipped (m5); the gates not green (M1).
- **Hosted CI on the implementer's first pushed head:** not green. On the frozen head `1c3d2264e3` (run 49191041831) the gate is red on the unit's own rows, as above; both reviewers read the run. The earlier run 49155922231 reads `gate ok` with every job skipped (the PR was a draft); see Relaxations.
- **Fix passes: three, with two merges of main and a closing commit.** Commit counts are first-parent on `embed/near-run` and `embed/near-run-pins`; "against main" is `git diff <main merged> <head> --shortstat`.
  - First (after the pair; `briefs/fix-near-run.md` @ `2ba83b0c89`, items 1 to 11): frozen head `ec90ea2147`. 19 commits: 15 of the lane, summed 34 files, +1,672 −1,397, and 4 merges of main, the last `8eec106852` (main `00bf4c5b75`). Against main: 42 files, +5,727 −44 at `1c3d2264e3`; 53 files, +6,034 −76 at `ec90ea2147`. The third distance was filed as a new P1 unit, not built. Both delta reports read the gates, the third distance's filing, the hold of a budget refusal and the fast named refusal fixed, and the wholeness search not fixed (R1 "fixed in part", R2 "not fixed"); they differ on items 7, 10 and 11.
  - Second (after the delta round; `briefs/fix-near-run-2.md` @ `8068d95bfa`, letters A to J): head `e921a69dc6`. In git, 23 commits: 22 of the lane (`b19a87c6f2`..`e921a69dc6`), summed 18 files, +2,415 −1,229, and one merge of main `ce76702ed2` (`4d1e39fbd9`). The analysis file says 24 lane commits and one merge. Against main: 56 files, +7,217 −73.
  - Merge of main `cf50f8350f`, before the third pass: `dd74f2d819`, then `df018f986d` and `2910fc0200` (the two summed 2 files, +43 −23). Against main: 56 files, +7,261 −128. The analysis file names eight conflicting files; R1's addendum report reads "all six conflicted files".
  - Third (after delta round 2 and the addendum; `briefs/fix-near-run-3.md` @ `d0e5fcf56a` items 1 to 9, items 10 to 13 by message): 13 commits, `c2f49a52b0`..`9e7425bc19`, 15 files, +684 −348. Against main `cf50f8350f`: 58 files, +7,587 −118.
  - Merge of main `bf4bee2c0d`, during delta read 3: `c50ae8dec6`, then `b173afe47b` and `a91260640d` (1 file, +3 −1 after the merge). Against main: 58 files, +7,589 −118. `embed/near-run` is at `a91260640d`.
  - Closing commit (after delta read 3's adjudication): `517f9b717a` on `embed/near-run-pins`, 5 files, +125 −29. The whole ring's K·ε arms accept any refusal the edge allows; the cells bars say how they are refreshed; the spline row says what it blocks; two P3 rows are filed (the part reading's stall stop, main's turned notch's print-only skip). Against main `bf4bee2c0d`: 60 files, +7,685 −118.
  - Second merge of main after the closing commit, made when work resumed after the usage limit: `4321b9f37a` (main `289bf39827`), committed 2026-12-19T19:24Z. Two files conflicted (`.config/nextest.toml`, `crates/geom-brep/src/lib.rs`), both resolved as the union of the two sides. Pushed to `embed/near-run` at 20:42Z. Against main: 60 files, +7,685 −118. Main had moved again by the push, so the PR conflicted and CI created no run.
  - Third merge of main: `c3e36d6d14` (main `6629bfb3b6`), committed 20:44Z. Only `.config/nextest.toml` conflicted, resolved by keeping both sides' slow-set lines. Against main: 60 files, +7,685 −118; the file set against main equals the unit's (`bf4bee2c0d..517f9b717a`).
- **Hosted CI on the final head** («TODO: final head»): «TODO: hosted CI result and run id on the final head».

## Quality of the review

- **First reviews, adjudicated together at 03:55Z, unblinded** (the orchestrator dispatched both and knew the arm). One fix brief from the union. TAKEN: the gates (both M1); R1 M2, the wholeness count; the third distance, filed as a new P1 unit that must land before no-run-gate (not built here: the brief named two asks); the refusal types and texts; the budget refusal held for the walk; a fast pin of a named refusal; the control poses; the weak assertions and the mutant table; the census-invisible ladders and the duplicated helpers; docs and stale rows (R2 M3, R1 m7); the small fail-loud items; `NearRun` moved to its own module. NOT TAKEN: `FaceRead` as a trait (its mismatched arms are unreachable); the two spellings of "seam" (no reason given); the `with_near_run_start` door (item 11 asserts what it guards); deferring the asks after the walk (against ruling B's order, a design question); building the third distance here. R1's delta report says these reasons hold; R2's does not address them.
- **The pair's correspondence, pre-note (unblinded, written before the coding returned).** Bilateral: the red hosted gate and the false "gates green" (MAJOR both, DEMONSTRATED both); the third distance (MAJOR both, BY-INSPECTION both); refusal texts not the cause; a budget refusal skips the walk; no fast row pins a named refusal; the census blind to the unit's raw ladders; rows describing retired code (R1 m7, R2 M3: a severity divergence); the stale survivor list; the control poses skipped; four style items. Unilateral, R1: M2, the wholeness ask refusing valid caps at `WITNESS_CELLS` (R2's claim 13 names the mechanism and holds the claim); m3, the nextest costs. Unilateral, R2: m7, the silent fall-throughs of `RUN_CUTS` (the coding reads this one as bilateral with R1's claim note and style bullet). Tally candidate: R1 M2.
- **Blind coding** (`docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7): A/B byte **60** (even: A = R1, B = R2), drawn 03:41Z. The coder read `A.md`, `B.md`, rules 5 and 6 and the first 40 lines of a format example. Result: 46 distinct findings; bilateral 28 (same severity 22: MAJOR/MAJOR 2, MINOR/MINOR 5, NOTE/NOTE 9, style/style 6; divergent 6); A-only 11 (MAJOR 1, MINOR 5, NOTE 2, style 3); B-only 7 (MAJOR 0, MINOR 0, NOTE 3, style 4). **Tally: A 1, B 0**, that is R1 1: the wholeness search refusing valid faces at `WITNESS_CELLS`, unilateral, MAJOR, code class, deduplicated and demonstrated. The coder flags the call that decides it: read as R2 raising it in passing in claim 13, the tally is 0 / 0. The pre-note made the same call. Criterion (e), the fair pair, cannot be judged from the reports. `A.md`, `B.md`, `blind-coding.md`: `analysis/second-reviewer/embed/PR-8408/` on `analysis/second-reviewer/embed-near-run`.
- **Delta round (both, one brief `briefs/review-near-run-delta.md` @ `d3618d22e2`, frozen head `ec90ea2147`; not blind-coded).** R1: NOT-MERGEABLE-AS-IS, 1 MAJOR, 7 MINOR, 9 claim notes, 6 style; rubric 4 / 3 / 4. R2: NOT-MERGEABLE-AS-IS, 1 MAJOR, 8 MINOR, 4 NOTE, 7 style; rubric 3 / 3 / 3. Both executed (R1: a cap table of 15 depths on seven charts in both orders at three ε, a hole fixture, a forced-budget run, 31 mutants over 45 rows, the gates and census; R2: a cap scan of 12 charts at three ε and three budgets, a forced-undecided probe, 9 mutant runs, the gates and the census on head and main, a moved-code diff).
  - **The MAJOR is bilateral and demonstrated, same severity.** R1 M1: on the sphere charted about (1,2,3), at ε 1e-9, caps 1.02 to 1.2 bands deep, each with a point past the band, refuse `Budget{WitnessCells}` in both orders. R2 X1: six caps refuse on three of 10 seeded tilted charts at ε 1e-9, depth is not monotone, and more refuse at 1e-6 and 1e-12; at 65,536 cells some clear, so the count decides them, and tilted 6 still refuses, so the count is not the only cause.
  - Bilateral MINORs: the refusal wording (R1 m6, R2 m2); the endpoint spellings (R1 m7, R2 m3); the endpoint census, red on main as well (R1 m1, R2 m4); the reach row's false reason (R1 m4, R2 m5).
  - Unilateral MINORs, all TAKEN. R1: the witness's on-face guard survives every row (m2); the one-disc premise is neither asserted nor varied (m3); survivor 6 is equivalent (m5). R2: no live row pins the hold (m1); the controls assert nothing below 1e-9 (m6); the named part is not the intended part (m7); the fast set (m8).
  - Adjudication (unblinded, 19:0xZ): the MAJOR and every MINOR TAKEN into the second fix pass, except the census, which the brief rules main's red (main's pins lag main's tree; the unit re-sets its pins at its next merge of main). Letter A goes cause first, with a STOP if no search meets the bar. ARGUED DOWN, as both reviewers judge them: a clamp hiding a value under ε (neither found one); `past_the_band(+∞)` reading past (sound if the placements are); `inf_not_past` and "prune dropped" surviving (cost only); the half turn falling back to the cover. No tally candidate (no unilateral MAJOR).
- **Delta round 2 (both, one brief `briefs/review-near-run-delta-2.md` @ `ab80bffc4f`, frozen head `e921a69dc6`; not blind-coded).** R1: APPROVE-WITH-FIXES, 0 MAJOR, 6 MINOR, 8 claim notes, 5 style; rubric 4 / 4 / 4. R2: APPROVE-WITH-FIXES, 0 MAJOR, 6 MINOR, 3 NOTE, 6 style; rubric 3 / 4 / 3. Both executed (R1: a scan of 20 new charts at 17 depths, both orders, three ε and two budgets, 15 mutants over 49 rows, the slow scan under two mutants, the gates and census; R2: a scan of 20 new charts at three ε and three budgets, 11 mutants, the author's scan at two ε, the gates and census on head and main). Both read the brief's account of the pass: the PR body still described `ec90ea2147`.
  - Bilateral: the within-band row pins the variant only (R1 m3, R2 m3); the fold row's name (R1 m4, R2 m6); the search's doc does not say what keeps the count from deciding (R1 m1, R2 style); test scaffolding interleaved in `a_point_clear_of` (both style); print-only skips (R1 m6, R2 m5).
  - A contradiction, settled by the brief: R1 calls the on-face key cost-only (the author's M16 survives; R1's foot-bound mutants are red); R2's `key_dropped` is red on the fast cap row. They are different mutations; the fix pass ran both and the doc states what each shows.
  - TAKEN from one side: R1 m2 (a spline other face, by inspection) filed; R1 m5 (`low_end` / `high_end` visibility); R2 m1 (caps 1.01 to 1.02 bands deep refuse on fresh charts, identically at every budget, so "1.02" becomes "1.1"); R2 m2 (the scan's catch narrowed to the build); R2 m5 (the hold pinned the other way). ARGUED DOWN: R2's M7 row (already filed P2; the arm can only lower a low end); M5, M14 and M18 (both judge them equivalent or cost-only). No tally candidate.
- **First merge addendum (`2910fc0200`, main `cf50f8350f`; one message to both).** R1: APPROVE-WITH-FIXES, 0 MAJOR, 2 MINOR, 2 NOTE. R2: APPROVE-WITH-FIXES, 0 MAJOR, 2 MINOR, 1 NOTE. Both executed (the census; R1 nine rows at three ε; R2 `run-gates.sh` and 27 rows at 1e-9). Bilateral: main's bracket loses its body pins on the merged tree (R1 m1 on the slit ring, R2 m1 on the dip, the notch and the slit ring); the re-pinned assertions are looser than main's (R1 m2, R2 m2). TAKEN, as items 10 to 13 of the third pass, sent by message (the analysis file names R2 m1 as item 12).
- **Delta read 3 (both, one brief `briefs/review-near-run-delta-3.md` @ `0081594947`, frozen head `9e7425bc19`; not blind-coded).** R1: APPROVE, 0 MAJOR, 0 MINOR, 4 NOTE (its opening line says three notes; its findings list four), 4 style. R2: APPROVE, 0 MAJOR, 0 MINOR, 2 NOTE, 2 style. Both executed (R1: ten mutant runs on 32 rows, nine of the pass's rows at 1e-6 and 1e-12, the gates and census; R2: five mutants on 22 rows, the gates, the doc gate and the census on a clean worktree).
  - Bilateral: the whole slit ring's cost at K·ε is the design at an undecidable edge (R1 NOTE, R2 item 13). Filed as a P3 row: the part reading has no stall stop.
  - TAKEN from one side, as one closing commit: R2 n1 (the K·ε arms accept any refusal the edge allows; R1 had confirmed the rounding reading, so the two agree on the fact and differ on what to pin); R1's notes on the cells bars (re-measure, never raise by hand) and on the spline row (say what it blocks: no-run-gate, PR 8537); R1's note on main's turned-notch print-only skip, filed and not fixed here. NOT TAKEN: R2's style note on the `Tally` alias.
  - Adjudication (unblinded, 12:5xZ). No tally candidate.
- **Second merge addendum (`c50ae8dec6`, main `bf4bee2c0d`, head `a91260640d`; sent to both at 12:5xZ on 2026-12-17).** R1: APPROVE, no findings; two combined-diff hunks, each keeping both sides; `FaceSense::ALONG` is the old `true`; 73 rows at 1e-9 and the census pass. R2: no report; its session hit the weekly usage limit at about 14:00Z with 74 rows passed and none red, and its third addendum covered this merge instead. Nothing to adjudicate.
- **Third merge addendum (merges 1 and 2; brief `briefs/review-near-run-merge-addendum-3.md` @ `9a5e9549bc`, sent to both at 19:3xZ on 2026-12-19; R2 read both merges, R1 merge 2 only).** R1: APPROVE, no findings; main's exports kept beside the unit's; the merged file set against main is exactly the unit's; the hold sites and the verdict order (`Crossed`, `Violated`, held or lower refusal, `Holds`) unchanged on the merged tree; 54 of 54 rows at 1e-9. R2: APPROVE on both merges, no findings; no unit file differs from `517f9b717a`; the asks' call site and the hold match line for line; 50 of 50 rows at 1e-9 (three slow rows left out for time). Bilateral, same verdict. Nothing to adjudicate.
- **Fourth merge addendum (merge 3 `c3e36d6d14`; brief `briefs/review-near-run-merge-addendum-4.md` @ `061b13d458`, sent to both at 21:0xZ).** Sent because main's `289bf39827..6629bfb3b6` moved `injective.rs` by +2,337 −240 (EMBEDCORNER's corner readings in the walk). R1: APPROVE, one NOTE. The slow-set names, compared as sets, drop nothing of main's but the unit's two renames. Main's rewrite of `present_plane` reaches one ask read, through `plane_part_corners`; by inspection it keeps the hull premise, and no row reaches the new arm, which the filed P2 plane-part row covers. 72 of 72 rows pass at 1e-9: the unit's 54, and main's 18 new `injective.rs` rows. R2: APPROVE, the same NOTE reached independently (the arm is reached only where placement falls back on a plane face, survivor M7); 631 of 631 rows at 1e-9, including the whole of `injective.rs`'s presentation, lens, tied and crease rows, with three slow rows left out. Bilateral, same verdict, same note. Adjudication (unblinded, 22:2xZ): nothing to take; the note is the filed P2 row's subject. No tally candidate.
- **The closing commit `517f9b717a` was read by the orchestrator only.** The analysis file says it is "folded into the merge addendum"; the addendum as sent names the head `a91260640d`, and the commit is on `embed/near-run-pins` alone.

## Time (wall-clock, as the harness, the reports and git report it)

| phase | from | to | wall-clock |
|---|---|---|---|
| implementation, first lane | 2026-11-30 (time not recorded) | hand-over, 2026-12-06 (time not recorded) | not recorded |
| implementation, second lane | 2026-12-06 (time not recorded) | the freeze, `1c3d2264e3` (the brief naming it committed 2026-12-13T23:55Z) | not recorded |
| first review, R1 | 2026-12-14T01:20Z | 02:13Z | about 53 m (the report: about 50 m) |
| first review, R2 | 01:20Z | 03:40Z | about 2 h 20 m (the report: the same) |
| blind coding | 03:42Z | 03:59Z | about 17 m |
| first fix pass | 03:55Z | `ec90ea2147` committed 2026-12-15T17:19Z | about 37 h 24 m |
| delta round, R1 | 17:24Z | 18:41Z | about 1 h 17 m (the report: about 75 m) |
| delta round, R2 | 17:24Z | 18:51Z | about 1 h 27 m (the report: 17:25–18:50Z) |
| second fix pass | 19:0xZ | `e921a69dc6` committed 2026-12-16T18:30Z | about 23 h 21 m to 23 h 30 m |
| delta round 2, R1 | 20:24Z | 21:50Z | about 1 h 26 m (the report: about 85 m) |
| delta round 2, R2 | 20:24Z | 23:41Z | about 3 h 17 m (the report: 20:25–23:40Z) |
| merge of main `cf50f8350f` | `dd74f2d819` committed 20:27Z | `2910fc0200` committed 2026-12-17T00:34Z | about 4 h 08 m between the commits |
| first merge addendum, R1 | 00:5xZ | 01:09Z | under 20 m by the dispatch time; the report says about 45 m |
| first merge addendum, R2 | 00:5xZ | 01:21Z | under 32 m by the dispatch time; the report says 00:49–01:22Z, about 35 m |
| third fix pass | 2026-12-16T23:5xZ | `9e7425bc19` committed 2026-12-17T11:36Z | about 11 h 37 m to 11 h 46 m |
| merge of main `bf4bee2c0d` | `c50ae8dec6` committed 11:44Z | `a91260640d` committed 11:50Z | about 6 m between the commits |
| delta read 3, R1 | 11:4xZ | 12:12Z | the report: about 30 m |
| delta read 3, R2 | 11:4xZ | 12:46Z | the report: 11:44–12:46Z, about 1 h |
| closing commit | not recorded | `517f9b717a` committed 12:59Z | not recorded |
| second merge addendum, R1 | 12:5xZ | 13:24Z | about 30 m |
| second merge addendum, R2 | 12:5xZ | cut by the usage limit, about 14:00Z | no report |
| the usage limit (lane and R2) | 2026-12-17 about 14:00Z | work resumed 2026-12-19T18:33Z | about 52 h 30 m |
| second merge of main | 18:33Z | `4321b9f37a` committed 19:24Z | about 51 m |
| third merge addendum, R1 | 19:3xZ | 20:22Z | about 47 m (the report: about 45 m) |
| third merge addendum, R2 | 19:3xZ | 20:45Z | about 1 h 10 m (the report: 19:36–20:46Z) |
| third merge of main | after 20:42Z's push | `c3e36d6d14` committed 20:44Z | about 2 m between the push and the commit |
| fourth merge addendum, R1 | 21:0xZ | 21:49Z | about 42 m (the report: about 75 m) |
| fourth merge addendum, R2 | 21:0xZ | 22:16Z | about 1 h 10 m (the report: 21:06–22:17Z) |

Dispatch to merge: from 2026-11-30 (time not recorded) to PR 8408's `merged_at`, «TODO: merged_at». Waits the agents did not cause, where known: the implementation phase includes a stop on the merged head (2026-12-05 19:44Z), a design fork answered by Ev (PR 8452, 2026-12-06) and the re-aim that followed; the first fix pass's hosted slow-set job died 4 of 4 times on a runner shutdown; R2's builds were killed for memory at three jobs in delta rounds 1 and 2, and R1's first build in delta read 3; the author's box failed the fast-set bars script (factor 0.61) in the third pass and re-timed rows alone; the lane and R2 hit the weekly usage limit from about 2026-12-17 14:00Z to 2026-12-19 10:00Z, and work resumed at 18:33Z; main moved twice more while the merges were gated, so each push found the PR conflicting; the lane's container restarted during the third merge's gates. Not subtracted.

## Tokens (as the harness reports them; a later phase is its session total minus the earlier reading)

| phase | input | output | cache read | cache write | cost, USD |
|---|---|---|---|---|---|
| implementation, and each fix pass | missing | missing | missing | missing | missing |
| first review, R1 | 217 | 121,080 | 25,219,556 | 444,644 | 15.94 |
| first review, R2 | 300 | 94,308 | 41,409,485 | 328,906 | 12.80 |
| delta round, R1 | 92 | 53,503 | 20,186,216 | 403,807 | 12.64 |
| delta round, R2 | 118 | 45,532 | 29,126,829 | 473,775 | 10.53 |
| delta round 2, R1 | 75 | 32,813 | 20,393,642 | 487,040 | 13.19 |
| delta round 2, R2 | 142 | 40,751 | 45,039,841 | 580,491 | 14.47 |
| first merge addendum and delta read 3, R1 | 77 | 24,975 | 22,682,802 | 1,072,496 | 22.70 |
| first merge addendum and delta read 3, R2 | 91 | 21,232 | 31,397,368 | 1,249,472 | 16.70 |
| second and third merge addenda, R1 | 56 | 13,572 | 18,177,061 | 614,409 | 14.01 |
| second (cut) and third merge addenda, R2 | 69 | 13,671 | 26,229,447 | 690,758 | 11.05 |
| fourth merge addendum, R1 | 28 | 8,032 | 9,481,444 | 19,487 | 2.53 |
| fourth merge addendum, R2 | 36 | 8,672 | 13,575,280 | 17,917 | 3.03 |
| blind coding | missing | | | | missing |

The first merge addendum and delta read 3 are one reading per reviewer: the two turns are not separable from the session totals. The session totals at that reading: R1 461 / 232,371 / 88,482,216 / 2,407,987 / USD 64.47; R2 651 / 201,823 / 146,973,523 / 2,632,644 / USD 54.50. R2's delta-round figure was read at 19:2xZ, after its turn ended; its first reading at 18:5xZ still showed the first round's totals. The second and third merge addenda are likewise one reading per reviewer (R1 read at 2026-12-19 20:23Z, R2 at 21:06Z): R1 517 / 245,943 / 106,659,277 / 3,022,396 / USD 78.48; R2 720 / 215,494 / 173,202,970 / 3,323,402 / USD 65.55. The fourth addendum's readings: R1 at 21:49Z, 545 / 253,975 / 116,140,721 / 3,041,883 / USD 81.01; R2 at 22:17Z, 756 / 224,166 / 186,778,250 / 3,341,319 / USD 68.58.

The implementer's sessions were not read at their phase boundaries, so no per-phase figure exists. No source records a reading of the first lane's session. The second lane's session, read once at «TODO: time of the implementer's token reading», showed «TODO: implementer's input, output, cache read, cache write and cost»; whether that is the session's whole usage since 2026-12-06 is «TODO: whether the reading is the session's whole usage».

## Relaxations and anything unusual

- **No method was relaxed for either reviewer.** Every brief, addendum and correction went word for word the same to both. The first round's opening prompt carried a mistyped brief sha (`d3716bedb8bb`); an identical correction went to both within a minute at priority now. At 01:58Z the body's sweep addendum went onto the body with the head unchanged, and an identical note went to both. No source records an interruption of either reviewer.
- **The implementer is not the Opus that rule 2 assumes, for the whole unit.** A Fable 5.2 lane began it on 2026-11-30 under the retired protocol; an Opus 5.5 lane carried it from 2026-12-06 and made every fix pass. The code under review is the work of both models.
- **The orchestrator's error.** The first brief and dispatch took the frozen head as `gate ok` on run 49155922231, made while the PR was a draft, in which every job is skipped. The first real gate on the head (run 49191041831, on readying) is red, as both reviewers' M1 says; checked from the check-runs at 02:15Z.
- **Inputs that moved under the pair.** R1's first report cites its probe branch at `bf5fd32ad6`; its session summary says the scripts moved to `34afbb0e13` after the report. Before the delta round the lane replaced the PR body (the orchestrator changed only the footer's session link). In delta round 2 both reviewers found the body still describing `ec90ea2147` and read the brief's account instead.
- **Main was merged into the branch four times during review**, each read as an addendum: `2910fc0200` (main `cf50f8350f`), read by both; `c50ae8dec6` (main `bf4bee2c0d`), read by R1 in the second addendum and by R2 in the third; `4321b9f37a` (main `289bf39827`), read by both in the third; `c3e36d6d14` (main `6629bfb3b6`), read by both in the fourth. Besides these, the first fix pass merged main four times and the second once.
- **R2's second merge addendum never finished**: the weekly usage limit stopped its session, and the lane's, at about 2026-12-17 14:00Z. R2's third addendum covered the merge it had not read, so every merge was read by both.
- **The third pass's items 10 to 13 went to the lane by message**, not in the committed brief.
- **The closing commit was read by the orchestrator only**, not by the pair.
- **The delta rounds, the addenda and delta read 3 were not blind-coded**; their correspondence above is the orchestrator's, unblinded.
- **Source disagreements, recorded as found.** The second pass's commits: 24 lane commits and one merge in the analysis file, 22 and one in git. The first merge's conflicting files: eight in the analysis file, six in R1's addendum report. R1's first addendum: about 45 m by its report, under 20 m between dispatch (00:5xZ) and delivery (01:09Z). `6a9e37c9b1`: the analysis file and the EMBED log call it a merge of main (`933ef3af2c`); in git it is a single-parent commit two after that merge (`632985c35e`). R1's delta read 3: "three notes" in its opening line, four NOTEs in its findings. R1's fourth addendum: about 75 m by its report, about 42 m between dispatch (21:0xZ) and delivery (21:49Z).
- Adjudication throughout was UNBLINDED.
