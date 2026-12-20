# PR 9650 — BOXFINISH, `spline-sense-gate`

- **protocol:** `97a6ab3606`, at the draw (2026-12-20) and at this recording (2026-12-20).
- **unit:** BOXFINISH, `a-spline-faces-material-side-is-read-by-no-sense-gate`. Check 6 reads a spline face's sense bit against its chart's signed loop area: the one face family it skipped. The PR claims RESTFRONT's row (P3 → P1) and closes the wrong-sense row into it. PR 9650 (`boxfinish/spline-sense-gate`, against main).
- **letter / tier:** H, DUAL, a concurrent pair, on the program's log at dispatch (the 2026-12-20 08:30Z entry), before the draw. The reason: "a gate every spline-bounded body passes through, deciding on a certified sign".
- **draw:** byte **41** → arm **FF** (2026-12-20T10:43:11Z; `analysis/second-reviewer/boxfinish-spline-sense-gate`, committed 10:46:13Z).
- **frozen head of the pair:** `76def5740f` (merge base with main `d86c590da1`).
- **final head:** `ee4be5859e` (the last small commit set), hosted run 50673348032 green at every step including `gate ok`, closure green.
- **agents:**
  - The implementer, both fix passes and the last small commit set are Opus 5.5, one session, `session_013QoYWVko3at4sX6dfCVhkt`, configured `opus`, last served `claude-opus-5-5` in the record. Its read at merge (2026-12-20T20:33Z): configured `opus`, last served `claude-opus-5-5`, worker epoch 4.
  - R1 is Fable 5.2 (`session_013QoYWVsV8sKHrg4gcPXCDo`, configured and last served `claude-fable-5-2` at release, 20:17Z). R2 is Fable 5.2 (`session_013QoYWVnnN8kznz5UmWdkYB`, configured and last served `claude-fable-5-2` at release, 20:17Z), a separate agent. Each ran its first review, delta read and last look in one session.
  - The orchestrator is Opus 5.5 (`session_013QoYWYDafoXFXBkoDoWM5w`, configured and last served `claude-opus-5-5` at this drafting).
  - The blind coder is a subagent of the orchestrator's session (2026-12-20). Its model is unknown: the record does not name it, and the harness reports no served model for a subagent.

## Quality of the implementation

| | R1 | R2 |
|---|---|---|
| verdict, first review | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 0 / 5 / 12 | 0 / 7 / 6 |
| executed | yes: an instrumented head with env-switched mutants and a read log, the whole sweep fast set, a slow slice, a topo slice, eight mutants, the slow red on the merge base, clippy; rows pushed (`6853c3c22a`) | yes: an instrumented head with env-switched mutants, a per-read log and timing, sweep, slow, step-import and step-export slices; rows pushed (`530f90fe68`); no base-tree build |
| idiom / structure | 4 | 3 |
| test quality | 2 | 2 |
| doc / comment honesty | 3 | 3 |

**MAJORs of the first reviews:** none. Neither review raised one, and no later round did: both delta reads and both last looks are 0 MAJOR.

**Rubric evidence, one line each:**
- Idiom: small, and it reuses the trim's chain reader; but the side was a raw interval test on a chart-unit area where both sibling arms use a named predicate metered to a length, and it was a third home for a loop's signed chart area.
- Tests: every face the PR's rows read was one shape (4 pieces, 1 loop, degree 1); lune dropped, lune halved, rings dropped, rings doubled and `Approx` skipped left every PR row green (both, by mutants).
- Honesty: "at `f64` the sign is the stored data's, rounding paid" was false; "which that row lists" pointed at a row that lists nothing; the body claimed the flux lane's form; the ratified README sentence had no main verb; the exemption list was not the code's.

**Spec deviations:**
- Reported: the instrumentation is not in the diff; the lens blade was not run on the base.
- SILENT: the side decided by a raw sign with no band or named predicate, against `[verdicts]` and the brief's "as the other arms do" (R2 M1); `topo::test_support::spline_chart_side` added and called by nothing (R1).

**Hosted CI on the implementer's reported head** (`76def5740f`, the head frozen for the pair): run 50612540888 red only in the slow step, on `side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`, red on main per nightly 50585610945. The kernel, lint and closure jobs are green. Whether an earlier head was pushed and run is not recorded (missing).

**Fix passes: two, then a last small commit set.**
- **First** (`probe/briefs/fix-spline-sense-gate.md` @ `5a7e3419b2`, 2 must-fix and 10 fix items, 3 left as notes, sent 2026-12-20 12:45Z on `bd731eade1`), head `07c9569ec6` at 15:31:22Z. The list asked for main and both review branches to be merged first. The side is now a metred margin (twice the signed chart area times the least metres per chart unit, over the perimeter) through the planar winding's own refinement ladder, one function both arms call. A margin inside the band reads Thin and is exempt. Corpus re-take: 974 agree, 21 disagree (all deliberate flips), 13 unread, given as "1,009 reads"; 6 of the unread are honest lofts that agreed before and now read no lever. Rows filed: RESTFRONT P1 (a wrong-sense wall whose loops wind a closed channel passes check 6), RESTFRONT P3 (no gate reads a ring's nesting on a spline face), QUAD P2 (a loop's signed chart area is read in three homes). Hosted run 50640911762 green at every step; closure 50640911766 green. The per-item dispositions are not in the record (missing).
- **Second, after the delta reads** (`probe/briefs/fix-spline-sense-gate-2.md` @ `1c3cdd10d2`, 7 items, style among them, sent 16:58Z), head `e3a55d5c77` at 18:25:25Z. The collapsed-side gap is filed as its own row, `work/boxfinish/a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it.md`, not closed here. A total cap on the ladder's work per face is restored. Hosted run 50660206344 green at every step; the head before it, `9737e5b92f`, was red only on the fast-set time gate, and one row moved to the slow set. The per-item dispositions are not in the record (missing).
- **Last small commit set** (sent inline at 19:27Z): the cap reads the uncut enclosure first, counts only the pieces a rung adds and keeps the finest rung reached; the mutant table names its rows; N1 goes in the filed row; `bool6r1`'s Undecided reads are listed. The orchestrator reads it, with no further review round. Head `ee4be5859e` at 20:32:43Z, hosted run 50673348032 green at every step. The orchestrator read the cap's diff: the stored chains are read first (`CHART_HALVINGS = [0, 4, 7, 10, 13]`), only curved pieces count, a rung is cut whole or not at all, and past the cap the finest rung reached answers. The 5000-gon row is on and reads `Positive`; a 300-arch trim reads its side; a new row holds a face still in band at the cap to `Undecided`; cap removed and cap doubled each red that row.
- The passes' line counts, and what each merge of main brought into them, are not recorded (missing).

## Quality of the review

**First reviews**, adjudicated together, unblinded (`PR-9650-adjudication.md` on the analysis branch), committed at 12:43:49Z with the A/B files, before the blind coder's result was read:
- TAKEN, must-fix: the side decided by a raw sign of a chart-unit area with no band (R2 M1, BY-INSPECTION; R1 MINOR 1, DEMONSTRATED: a thin rational triangle of exact area +1/15106 reads `Ok(Negative)` at `f64`; R2 N1 on "rounding paid"), graded MINOR but must-fix; code no PR row holds (both, DEMONSTRATED by mutants).
- TAKEN: the ratified README sentence (both); the exemption list not the code's (R2 M4, R1 NOTE 8); the residue with no file and three sentences saying otherwise (R1 MINOR 4, R2 M5 and M6); stale pointers (R1 MINOR 5); the body's unread causes (R2 M7, R1 NOTE 17); one home for the loop's chart-area sign, and the flux-lane form corrected (both, style; R1 NOTE 15); stale prose (both); the sweep list missing check 9's spline skip (both); `unreachable!` for a non-spline surface and the uncalled helper (both); `kernel_sidecar_fields_match_live_kernel` red on five fixtures (R2), taken as a check on the merge base. That check's result is not recorded (missing).
- ARGUED DOWN or left as notes: uniform halving (both; no honest body needed it); the cause typed and then dropped (R2 N4; the brief's "listed" meant the class); `orientation_refused` carrying spline faces into the skip list (R2 S8; harmless while that arm skips splines); summing the rings (both; kept, item 2 covers it); the check-4 comment (both; their rows now pin it); the dispatch's missing 08:30 log entry (both; the orchestrator's error).
- DUPLICATE: none marked. Findings both raised were taken as one item each.

**Blind coding** (`docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7):
- A/B byte **120** (even: A = R1, B = R2), drawn 2026-12-20T12:41:25Z. The coder read only `A.md`, `B.md`, rules 5 to 7 of this protocol and rules 6 and 7 of the dual-review protocol.
- MAJOR: 0 bilateral, 0 unilateral-A, 0 unilateral-B.
- MINOR: 9 bilateral (severities agree in 6; A higher once, B twice), 4 unilateral-A, 2 unilateral-B. NOTE: 12 bilateral (8 of them claim confirmations; 2 cross-tier), 4 unilateral-A, 5 unilateral-B. Spec deviation: 1 unilateral-A (silent). Style: 4 bilateral, 4 A-only, 3 B-only. CONTRADICTED: 1, at NOTE (F17, the body's "no band and no ε enter": A says not exact, B says true).
- The coder's alternative readings: F13 (the raw sign, unilateral-B MINOR) becomes bilateral cross-tier if A's rubric line and style Q4 count as raising it; F22, F27 and F19 each become bilateral on a looser reading; splitting F12 adds three unilateral-B MINORs; dropping B's unlabelled Claims entries removes F25 and makes F23 and F28 unilateral-A. None changes the MAJOR count.
- `A.md`, `B.md` and `coding.md` are in `analysis/second-reviewer/boxfinish/PR-9650/` on `analysis/second-reviewer/boxfinish-spline-sense-gate`.

**The pair's correspondence.** The bilateral headline: both found that every face the PR's rows read is one shape and that five arms are seen by no row (DEMONSTRATED by mutants), both found "rounding paid" false at `f64` (R1 with a red witness, R2 by inspection), and both found the ratified README sentence broken and the exemption list and residue unfiled. Unilateral R1 over R2: four MINORs (the README premise undisclosed, the dead test name, two stale RESTFRONT pointers, IMPORTGATE's note; all BY-INSPECTION), four NOTEs, one silent spec deviation. Unilateral R2 over R1: two MINORs (the raw sign with no band, BY-INSPECTION and SILENT; a third unread `Approx` face missing from the body, DEMONSTRATED by measurement), five NOTEs.

**Final tally: 0.** No candidate: neither report raised a MAJOR, so no row meets rule 6(a), and no later round raised one.

**Delta read**: both reviewers in their first-review sessions, identical briefs, frozen head `07c9569ec6`, sent 15:31Z. The briefs are not on `boxfinish/briefs` (their text is missing). R1 APPROVE-WITH-FIXES, R2 APPROVE-WITH-FIXES, no MAJOR, both executed.
- Both: the lever that meters the chart margin is one floor over the loops' window, so every spline wall with a collapsed side reads `NoLever` and is exempt (both DEMONSTRATED: R1 31 reads in 10 rows over the whole sweep fast set, and a flipped wedge wall passes; R2 139 reads over 18 rows in its slice). Every such wall read and agreed at `76def5740f`.
- R1 only: the lever 10⁶ too large is unseen by the PR's rows (DEMONSTRATED); `Chain(NoCells)` unlisted; the body's counts do not add. R1's counts: 4 MINOR, 2 NOTE. Rows pushed (`6970bb366e`, one `#[ignore]`d and red at the head).
- R2 only: three too-large lever mutants are unseeable, since an in-band wall is not buildable through loft (DEMONSTRATED); dropping rings shrinks the margin and a thin frame is unpinned (BY-INSPECTION). R2's counts: 3 MINOR, 7 NOTE. No new row.
- TAKEN: the collapsed-side gap, filed as its own row rather than closed here, decided without Ev (a coverage loss, never a refusal; main reads no spline face); R1's lever row merged and the too-large mutants re-run; R2's loft argument and the ring margin stated in the body; `Chain(NoCells)` listed; the body's counts corrected. A second lost-lever way (the window past the knot domain on a closed chart, BY-INSPECTION, unsure) is noted in the new row only.
- The NOTEs' content and adjudication are not in the record (missing).

**Last look**: both reviewers in the same sessions, identical briefs, frozen head `e3a55d5c77`, sent 18:28Z. Both APPROVE-WITH-FIXES, 0 MAJOR, 2 MINOR, and the two MINORs are bilateral, both DEMONSTRATED by rows.
- The new cap exempts a face by its size before any enclosure is read, and counts straight pieces (R1: a face of more than 256 curved pieces; R2: a 5000-gon reads Undecided).
- The lever mutants the body called unseeable are seen by a row at a stated band (R1: on the domed top, assertion added; R2: on a stretched chart, lever ignored, the larger arm and ×10⁶).
- R1 5 NOTE, row `d2db141735`; R2 3 NOTE, row `f0bd1fff09`. The NOTEs' content and adjudication are not in the record (missing). The last set merged both rows.
- Both MINORs TAKEN into the last small commit set. Both reviewers released.

## Time (wall-clock, as the harness and the unit's log report)

| phase | from | to | wall-clock |
|---|---|---|---|
| implementation | session created 2026-12-20T08:29:09Z | reported before the draw at 10:43:11Z (exact time missing) | missing |
| hold, and a head the implementer moved after the freeze | told to hold 10:45Z | `bd731eade1` reported 11:23Z | not a review phase |
| first review, R1 | 10:47:21Z (session created) | 12:16:17Z (report queued) | 1 h 29 m |
| first review, R2 | 10:47:22Z (session created) | 12:28:12Z (report queued) | 1 h 41 m |
| blind coding | A/B files committed 12:43:49Z | coding committed 12:48:09Z | under 5 m from the commits; its own duration missing |
| first fix pass | list 12:45Z | report 15:31:22Z | about 2 h 46 m |
| delta read, R2 | 15:31Z | 16:42:40Z | about 1 h 12 m |
| delta read, R1 | 15:31Z | 16:49:54Z | about 1 h 19 m |
| second fix pass | list 16:58Z | report 18:25:25Z | about 1 h 27 m |
| last look, R1 | 18:28Z | 19:07:36Z | about 40 m |
| last look, R2 | 18:28Z | 19:24:18Z | about 56 m |
| last small commit set | sent 19:27Z | report 20:32:43Z | 1 h 06 m (a main merge and a hosted run included) |

Dispatch to merge runs from the implementer's session creation, 2026-12-20T08:29:09Z, to the PR's `merged_at`, which follows this commit. Waits the agents did not cause are not recorded (missing).

## Tokens (as the harness reports them)

| phase | input | output | cache read | cache write | cost, USD |
|---|---|---|---|---|---|
| R1, first review + delta read + last look (cumulative at release, 20:17Z, worker epoch 5) | 929 | 170,672 | 51,379,876 | 1,300,040 | 35.88 |
| R2, first review + delta read + last look (cumulative at release, 20:17Z, worker epoch 4) | 911 | 152,021 | 62,435,831 | 1,068,186 | 35.68 |
| implementer session, worker epoch 4, at the last set's report (20:33Z) | 1,802 | 237,458 | 154,591,625 | 1,443,931 | 47.24 |
| blind coding | missing | missing | missing | missing | missing |

- Each reviewer's three phases are **missing** apart: no read was taken at the first report, the delta report or the last look. The figures are cumulative over the session's current worker epoch only. Whether earlier epochs' counts are carried into it is not recorded, so each figure may cover less than all three phases.
- The implementation, the two fix passes and the last small commit set are **missing** apart: they ran in one session, and no read was taken at any report.

## Relaxations and anything unusual

- **No method was relaxed for either reviewer.** The first dispatch message was identical for the two but for the review branch's suffix and the session title's last digit. The delta-read and last-look briefs were identical too.
- **The head moved after the freeze.** At 11:23Z the implementer reported `bd731eade1`: a merge of main (`7d150e50b9`) and one test commit, three single-wall flip rows asked for before the hold. The reviewers stayed on `76def5740f`. The fix pass built on `bd731eade1`, and the delta read covered both commits.
- **The leak checks** before briefing (10:4xZ) and after the body changed (11:25Z) found no model, arm or reviewer named in the body or thread.
- **The review brief's criterion was wrong.** "Tightening ε cannot flip a verdict" was the orchestrator's test and missed the raw sign; both reviews raised the sign anyway. The dispatch also cited an 08:30 log entry that was on `boxfinish/orchestrator` only.
- **A coverage loss is filed, not closed.** The first fix pass made every collapsed-side spline wall exempt (`NoLever`); the orchestrator decided without Ev to file it as its own row.
- Inherited reds during the unit, main's: `side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it` (red on the merge base, by R1's run). `kernel_sidecar_fields_match_live_kernel` was red on five fixtures at the frozen head; whose it is was asked of the fix pass, and the answer is not recorded (missing).
- Adjudication throughout was UNBLINDED.
- The last small commit set is read by the orchestrator alone, with no further review round.
