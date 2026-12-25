# Draw: PR 11002 (BOXFINISH), a found meeting answers for its stretch

- date: 2026-12-25 (first review's dispatch)
- protocol: 1a8bbd36424
- letter M, tier DUAL (sequential: the second review runs only if the first raises a MAJOR), logged in work/boxfinish/log.md before this draw
- byte: 206 -> arm OO (second reviewer: a second Opus)
- frozen head of the first review: 0205dd1fb55f94f154175e90e4217a4a86add82a

## First review

Session `session_013QoYWXdTatVzLDV2Sk1JZh`, served by claude-opus-5-6 (the harness's
`last_served_model` when its report arrived). Frozen head 0205dd1fb55f94f154175e90e4217a4a86add82a.
Dispatched 2026-12-25T05:20:22Z, reported 05:58:57Z. Tokens: output 56,002; cache write
284,223; cache read 7,227,956; input 54. Verdict NOT-MERGEABLE-AS-IS; MAJOR 1 (DEMONSTRATED),
MINOR 5, NOTE 3; rubric 4 / 3 / 3. It ran probes, draws and four mutants. The report is in
`boxfinish-walk-answers-review-1.md`.

Adjudication (the orchestrator's, unblinded): M1, m1, m2, m4, m5, n1, n2, n3 TAKEN; m3 taken as a
NOTE (an end owns what is joined to it, C5; the onecopy row says that its bound is gone). The
MAJOR means that a second review runs after the fix pass: arm OO, a second, fresh Opus.

## Second review

Session `session_013QoYWUtrxgJtBY37Y6fY3Q` (arm OO, a fresh second Opus), dispatched
2026-12-25T10:14:06Z on the fix pass's frozen head b8c389a48f0467b52830b9d15e0af84d612435a0, the
whole unit, by `probe/briefs/11002/review-second.md` at c547200b4ee951b2a6f58a4a73c57ed9e8be625f on
`boxfinish/briefs`: the same claims, with the changed rule in them, the adjudicated findings whose
fixes it confirms, and one more claim (no meeting lost with the walk's real steps, where a random
polish loses some). Fix pass: seven commits since 0205dd1fb55f94f154175e90e4217a4a86add82a, all
eight findings and the style points worked.

Reported 2026-12-25T11:24:33Z (the MAJOR sent ahead at 11:12:48Z), served by claude-opus-5-6 (the
harness's `last_served_model` when its report arrived). Tokens, read at 11:38Z from the harness,
its checks after the report included: output 102,570 / cache write 354,683 / cache read 17,269,515 / input 112. Verdict NOT-MERGEABLE-AS-IS; MAJOR 1 (DEMONSTRATED), MINOR 3, NOTE 3; rubric 4 / 3 / 4. It ran
probes, draws, eleven faults and a trial merge with PR 11050. The report is in
`boxfinish-walk-answers-review-2.md`.

Adjudication (the orchestrator's, unblinded):

- M1 TAKEN: the PR lands after PR 11050, whose rule loses none of the folds, alone and merged. The
  first review did not raise it. The hole was known as a tracker row, with random places alone.
- m1 TAKEN. m2 TAKEN (the doc, read again on the merge with 11050).
- m3: the bracket's upper end over a box TAKEN; `at_its_root` and `witnessed` TAKEN as "a row, or the
  test goes"; the farthest meeting in place of the nearest ARGUED DOWN (cost alone, as claimed).
- The three notes TAKEN. Style: all TAKEN but `speeds` (a sentence) and the row that passes if every
  draw refuses (ARGUED DOWN: other rows cover it, as the report says).

What it raised that the first did not: M1, m1, m2, m3 and all its notes.

After the report (11:37Z), on its trial merge with 11050: 116 answered readings over `Sym<Interval>`
boxes, none different from a member's, all at corners; a crossing inside both spans is untested there.
Wild places: 19 wrong of 642 answered without 11050, 1 of 625 with it. Real steps: nothing lost; 24 of
the 26 new answers kept; 7 of 2,700 readings that main answers are refused on `OneStretch`.

## The second review's last check, 2026-12-25 15:15Z

At 01cb23afef, on PR 11050's head: APPROVE-WITH-FIXES, to land after PR
11050. New: 0 MAJOR, 1 MINOR (a doc comment that states a relation the
wrong way round), 2 NOTE. All three TAKEN. Its earlier M1, m1, m2 and m3
are closed. The text is at the end of `boxfinish-walk-answers-review-2.md`.
