# ONEROUND's draws

Protocol `a1a39cc344`. Even is Opus, odd is Fable. Each unit's letter and tier were logged in `work/oneround/log.md` before its byte was drawn.

| drawn | unit | PR | letter, tier | byte | arm |
|---|---|---|---|---|---|
| 2026-12-22 23:30Z | the main reds | 9825 | M, single, FULL | 242 | Opus |
| 2026-12-23 00:54Z | the spline tube check | 9842 | M, single, FULL | 77 | Fable |
| 2026-12-23 05:41Z | the dual's role | 9907 | M, single, FULL | 128 | Opus |
| 2026-12-23 09:49Z | the gathered tie (LEVER's) | 10017 | M, single, FULL | 94 | Opus |
| 2026-12-23 20:29Z | the near-tangent line | 10260 | M, single, FULL | 37 | Fable |
| 2026-12-24 01:07Z | the motion step, first half | none yet | M, single, FULL | 23 | Fable |
| 2026-12-24 01:25Z | a line's run on a cone | none yet | M, single, FULL | 45 | Fable |

Finishing as drawn before this protocol, no row: PRs 9767, 9607, 9599, 9580, 9031.

## Figures kept for the rows

**PR 9842.** Review: served version Fable 5.2 (`last_served_model`, read 2026-12-23 02:52Z); dispatched 00:54:31Z, reported 02:51:29Z; output 96,566 tokens (41,451 thinking), cache write 358,870, cache read 24,164,061, uncached input 1,943; a container restart mid-suite cost it one re-run of the integration binary. Implementation: Opus 5.5; 20:07:39Z to 00:54:01Z (base merge and filing included); output 155,379 (60,774 thinking), cache write 445,032, cache read 60,673,744, uncached input 2,832. Fix-pass figures are the session's totals less these.

**PR 9907.** Review: served version Opus 5.6 (`last_served_model`, read 2026-12-23 06:25Z); dispatched 05:42:35Z, reported 06:24:18Z; output 61,385 tokens, cache write 348,319, cache read 8,354,676, uncached input 3,576. Implementation: Opus 5.6; dispatched 2026-12-22 21:09:28Z, PR and report 05:41:09Z; output 112,278 (22,732 thinking), cache write 622,862, cache read 25,466,226, uncached input 4,105, read at 06:22:19Z, so its planted runs and the matching of main's reds during the review are in it. Fix-pass figures are the session's totals less these (a seed replay on main is in them too).

**PR 9825.** Review and delta read: served version Opus 5.6 (read 2026-12-23 06:18Z); first review dispatched 2026-12-22 23:30:40Z; delta read dispatched 05:31Z, reported 06:18:04Z.

**PR 10017.** Implementation: Opus 5.6 (`last_served_model`, read 2026-12-23 09:49Z); session created 2026-12-22 21:09:31Z, PR and report 2026-12-23 09:48:20Z (step 1's report and its approval, 21:28Z, and container restarts are in it); output 178,154 tokens, cache write 812,328, cache read 33,847,959, uncached input 6,659. Frozen head `fd55b6dd67`. Review dispatched 2026-12-23 09:50:03Z. Fix-pass figures are the session's totals less these.

**PR 10017, kept figures (2026-12-23T10:30Z).** Reviewer `session_01EdpJs7ZyjdV5C7re8TZGFX` served Opus 5.6; 09:50:03Z → 10:25:50Z; output 69,246, cache write 350,186, cache read 11,150,920, uncached 1,818. Report `0ed38b2d48`: APPROVE-WITH-FIXES, 1 MAJOR (DEMONSTRATED at a predicate, no Boolean reaches it), 3 MINOR, 6 NOTE, 11 style; rubric 4/4/3; silent deviations 2 (the curved window; the doubled samples). Executed: topo fast set, 278,816 decided classes, 15 mutants (5 survive), 32 Booleans a radius. Adjudication: MAJOR TAKEN as a row at today's outcome, evidence and body text (the fault is main's, the unit widens it by one distance; the fix is another unit's). MINOR 1, 2, 3 TAKEN; NOTE 1, 2, 4 TAKEN, 5 to be looked at, 3 and 6 no change; style 1–6, 8, 9, 11 taken, 7 conditional, 10 no change. Implementation totals before the fix pass: output 178,154, cache write 812,328, cache read 33,847,959, uncached 6,659. Hosted CI on first pushed head: cancelled while queued.

**PRs 9907 and 10017: rows landed on main 2026-12-23** (`docs/reviewer-compare-log/rows/`).

- PR 9825: delta read 2 dispatched 2026-12-23T18:10Z to the same reviewer, on `bc69dc2725` (rule 3: the same arm). It also runs half of the unit's slow sets, a relaxation to record: its time and tokens for that phase include a run the other arm would have been given too.
  Implementer totals at 18:03Z: output 293,741 (88,531 thinking), cache write 2,073,963, cache read 123,717,453, uncached 2,999.
- PR 9825: delta read 2 reported 2026-12-23T19:24:32Z: APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 5 NOTE, 5 style, `da0c7a9929`; executed (1.8M runs, 776 rows). Adjudication (unblinded): TAKEN m1 m2 m3 n4 s1 s2 (conditional) s3 s4 s5; filed n1+n3, n5; no change n2.
- The near-tangent line: letter and tier logged 2026-12-23T19:30Z (`work/oneround/log.md`). Implementer `session_01EdpJs4rQs38RtdfaieDGSP`, created 19:30:11Z, code reported 20:28:29Z; frozen head `1541ba5339`, base `44f3cb90ad`; reviewed on the branch, before a PR exists (it is stacked on PR 9825).
- The near-tangent line: reported 2026-12-23T21:35:38Z (dispatched 20:30:26Z; 1 h 5 min), `05d5d5b094`; served version Fable 5.2 (`last_served_model` claude-fable-5-2, read 21:37Z; it reads as one model throughout). APPROVE-WITH-FIXES, 0 MAJOR, 5 MINOR (all DEMONSTRATED), 4 NOTE, 14 style; rubric 4/3/3; silent deviations 3 (readings that move to a refusal or `Inside`; refusal variants that move; `between` no longer certifying its first parameter). Executed: 120,000 f64 runs in exact arithmetic, 60,000 boxes, 131 body pairs on head and base, 11 mutants (6 survive, 1 a dead arm). Adjudication (unblinded): TAKEN MINOR 1 (as rows, evidence and body text; the rule is ratified), 2 (body), 3, 4, 5; NOTE 3 (to file); style 1, 2, 3 (one change), 4, 5, 6, 7, 9, 12; no change NOTE 1, 2 (one doc line), 4, style 8, 10, 11, 13, 14 (optional). Tokens: not yet in the session's record.
- The near-tangent line is PR 10260 (opened 2026-12-23T23:29Z). Reviewer's tokens, its one turn: input 135, output 97,642 (47,244 thinking), cache write 268,621, cache read 16,450,180; 3,847 s. Implementer: session total at 21:34:06Z input 11,340, output 190,471, cache write 704,273, cache read 24,181,838; the fix pass's turn (to 22:23:27Z) 4,582 / 45,931 / 140,334 / 7,864,258.

**PR 10260: row landed on main 2026-12-23** (merge `4bfd9e8e6d`).

- The motion step, first half: letter and tier logged 2026-12-23 23:52Z (`work/oneround/log.md`). Implementer `session_01EdpJs8owQU8YZBKYaCn9eB`, created 2026-12-23T19:29:15Z, freeze reported 2026-12-24T01:06:16Z; served version Opus 5.6 (`last_served_model`, read 00:51Z); frozen head `1e9eded12e`, base `ca18c0256e`; reviewed on the branch, before a PR exists (it is stacked on PR 9031). Drawn and dispatched 2026-12-24 01:07Z.
  Reviewer `session_01EdpJs52QdohRqDjAE2h1YL`, dispatched 2026-12-24T01:07:58Z. The implementer goes on with the unit's runs and the next PR during the review, so its later figures are not this unit's alone.
- A line's run on a cone: letter and tier logged 2026-12-24 00:39Z (`work/oneround/log.md`). Implementer `session_01EdpJs4rQs38RtdfaieDGSP` (the near-tangent line's, so its figures are the session's totals less those kept for PR 10260), freeze reported 2026-12-24T01:24:33Z; frozen head `0143235b60`, base `4bfd9e8e6d`; reviewed on the branch, before a PR exists. Drawn and dispatched 2026-12-24 01:25Z.
  Reviewer `session_01EdpJs4yF8sD8uNJuKE5Qi6`, dispatched 2026-12-24T01:25:46Z. The implementer's session totals at the freeze: uncached input 19,315, output 352,768, cache write 1,159,072, cache read 56,772,526 (PR 10260's phases included).
- The cone's run, during its review: the lane's own run of topo's fast set on the frozen head found one red at 01:41Z (`a_meeting_at_the_spans_end_is_not_the_crossings`): topo's stretch reading has no cone arm, so a run joined to an end near a face's rim refuses where the crossing was read `in`. Not told to the reviewer, so that what it finds is its own. The repair is built on `oneround/cone-line-run-wip` and widens the unit into topo; the same reviewer reads it after the fix pass (rule 3).
