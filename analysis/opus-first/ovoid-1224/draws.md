# OVOID: draws of the Opus-first dual review

Letter and tier of each unit were logged in its row and in `work/ovoid/log.md` before its draw.

| PR | unit | letter | byte | arm | drawn (UTC) | protocol | frozen head |
|---|---|---|---|---|---|---|---|
| 10340 | spans apart | H | 30 | OO | 2026-12-24 06:04Z | 1a8bbd3642 | f5d63dee5c |
| 10332 | meeting kind | H | 28 | OO | 2026-12-24 07:02Z | 1a8bbd3642 | 108c4161cf |
| 10462 | plane instance | H | 2 | OO | 2026-12-24 07:48Z | 1a8bbd3642 | 57bf59f0a1 |
| 10328 | spheroid kind | H | 206 | OO | 2026-12-24 07:54Z | 1a8bbd3642 | a13b0fc0f2 |

PR 10340: the pair was dispatched together at 2026-12-24 06:05Z on f5d63dee5c and held at 06:09Z, both with the same words, because the author asked to finish points that were owed before the freeze. No report existed. The same two agents review the new head, whose commit is added here. The draw stands.

PR 10340: new frozen head ea3e6f9efd, sent to both reviewers at 2026-12-24 07:44Z in the same message. The stage's code is as at f5d63dee5c; docs, three rows, a filed row and a merge of main are new. Both had read the old head for about four minutes. The review's time counts from the release.

PR 10332: reviewer w9 reported at 2026-12-24 07:51Z, started 07:03Z (48 min). Report 6fa95d7efe on `ovoid/review-meeting-kind-w9`. Served Opus 5.6; output 83,533 tokens, cache read 13,072,662, cache write 440,024, cost $7.81. Its findings are held until r4 has reported.

PR 10462: the pair (h3, t8) was created at 2026-12-24 07:49Z with identical briefs, and the account's session limit refused both starts. Asked again, with the same words, at 07:51Z. Both started then, within a second of each other, at 07:51Z, and the time counts from there.

PR 10340: k7 started on the release of 07:44Z. The account's container limit refused m2 a machine at 07:44Z, 07:47Z and 07:52Z, so m2 has not started on the new head. Both had the same release text; m2 also gets one-line asks to start. Each one's time counts from its own start, and k7's findings are held until m2 has reported.

PR 10328: the pair (p5, v1) runs as two subagents on the orchestrator's own machine and not in cloud sessions, because the account's container limit refuses new ones. Each has its own worktree. Started together at 2026-12-24 07:57Z with identical prompts. They share four cores and the build slots, so their times are not comparable with those of the cloud pairs.

PR 10332: R1 = r4 and R2 = w9, by order of dispatch. r4 reported at 2026-12-24 08:00Z, started 07:03Z (57 min), report 898f5c7579 on `ovoid/review-meeting-kind-r4`. Served Opus 5.6; output 55,253 tokens, cache read 6,840,572, cache write 292,073, cost $4.81. Blind coding byte 18: A = R1 (r4), B = R2 (w9) (even: A = R1). Fix pass sent 08:01Z.

Pre-note (orchestrator, unblinded). Bilateral: a touch's sides read wrong on a circle of about the band's size (w9 MAJOR, r4 MINOR); the witness search's midpoint probe (both MINOR); no row at the census call sites; the moved verdict understated; the audit text's definite margin; the arc on another turn. Only w9: two crossings merged as one `Crossing`; the silent `Escalated`; `beside` and sigma without rows. Only r4: seam, wrong-edge guard and swapped touch without rows. Tally candidates: none, since the one MAJOR is bilateral. Adjudicated MAJOR, all findings TAKEN.

PR 10332: blind coding done (`pr-10332/coding.md`). Tally 0. Seven defects bilateral; unilateral A (R1) 5 NOTE; unilateral B (R2) 1 MINOR and 5 NOTE. It agrees with the pre-note, apart from the split by part of r4's M3. The coder's one doubt, the silent `Escalated`, is kept inside M1: one cause, and one fix.

PR 10340: m2 never got a machine for the new head (refused at 07:44Z, 07:47Z, 07:52Z, 07:54Z, 08:00Z and 08:12Z). It read the first head for about four minutes and made no finding. A fresh Opus agent, n6, takes its place as R2, on the orchestrator's own machine, with the same brief and the same release text. Started 2026-12-24 08:14Z. The draw and the arm (OO) stand. k7 has not reported, so nothing of it could reach n6. m2 was told to stand down.

PR 10462: R1 = h3 and R2 = t8, by order of dispatch. t8 reported at 2026-12-24 08:13Z, started 07:51Z (22 min), report bbc4d7b4db on `ovoid/review-plane-instance-t8` (it corrects the commit before it). Served Opus 5.6; output 74,501 tokens, cache read 6,803,024, cache write 407,223, cost $6.12. Its findings are held until h3 has reported.

PR 10462: at 08:17Z the author reported a new head, 4c0b7f1925, which mends a defect that the author found in the lowering (a short arc's image off its own vertices). A message of mine had reached the lane late. Both reviewers stay on 57bf59f0a1, so the pair is on one head, and neither is told. The author's own find counts as the author's, whoever else raises it.

PR 10462: h3 reported at 2026-12-24 08:20Z, started 07:51Z (29 min), report b3a9ac96ca on `ovoid/review-plane-instance-h3`. Blind coding byte 235, odd: A = R2 (t8), B = R1 (h3). Fix pass sent 08:23Z.

Pre-note (orchestrator, unblinded). Bilateral, each MAJOR to one and MINOR to the other: the short arc's image (h3 MAJOR, t8 MINOR; the author found it too, before either report); the gap that compares a point with itself (t8 MAJOR, h3 MINOR). Bilateral: no row for the holder's ends; "no caller asserts it"; an edge off its face. Only h3: refusals at `Interval` and ε 1e-12; an arc's two sources for its vertex. Only t8: the reachable assertion. Tally candidates: none. Both MAJORs upheld, all findings TAKEN but two that are filed.

PR 10462: h3 served Opus 5.6; output 72,492 tokens, cache read 8,965,200, cache write 269,050, cost $5.40. Blind coding done (`pr-10462/coding.md`): tally 0, eight defects bilateral, unilateral A (R2) 3 NOTE, unilateral B (R1) 2 MINOR and 1 NOTE. It agrees with the pre-note but for the reachable assertion, which it matches in part to h3's MINOR 5.

PR 10340: R1 = k7, R2 = n6 (in m2's place). k7 reported at 2026-12-24 08:25Z, 41 min after the release (and about four minutes before the hold), report cc3974a8d0 on `ovoid/review-spans-apart-k7`. Its tokens are still to be read. Its findings are held until n6 has reported.

PR 10480 (`ellipse_to`): single FULL as its row says, one Opus reviewer (d5, `session_01EdpJs5XZ5QAMhjbcRk2qcj`), no draw and no row. Head 8355b69054, brief 1845801224, running since 2026-12-24 08:30Z.

PR 10332: fix pass 08:01Z to 10:29Z (2 h 28 min), new head 13eda1b0dc. w9 reads it from 10:31Z (points 1 and 2, and the argument that the witness needs no touch).
PR 10355: single; second read APPROVE-WITH-FIXES at 3851567ec5 (a4efc6ae5d), last pass sent 10:06Z.

PR 10340: n6 reported 2026-12-24 ~10:44Z, started 08:14Z (150.8 min, 288,419 tokens, 63 tool uses; about 96 minutes were a wait for this machine's one build slot, and the orchestrator asked it to finish at 10:20Z, so its mutants never ran), report 2925ef640d on `ovoid/review-spans-apart-n6`. Both APPROVE-WITH-FIXES: k7 0/3/7, n6 0/3/6. Rubric k7 4/4/3, n6 4/4/4. Blind coding byte 34, even: A = R1 (k7), B = R2 (n6). Fix pass sent 10:47Z.

The pair is uneven in means: k7 had a cloud machine, and n6 shared a local one. Say so in the row.

Pre-note (orchestrator, unblinded). Bilateral: the feet on the log (MINOR both); no row on the log; the marker's class; the unreachable concentric arm; coordinates' rounding far out; the feet read twice; the one-curve reading read twice. Only k7: spans that share an end; memory on one pair. Only n6: the lanes part on `shared`; the dropped one-curve reading. Tally candidates: none. All TAKEN.

PR 10340: k7 served Opus 5.6; output 57,908 tokens, cache read 10,997,152, cache write 454,924, cost $7.00. Blind coding done (`pr-10340/coding.md`): tally 0; six defects bilateral; unilateral A (R1) 1 MINOR and 4 NOTE, unilateral B (R2) 2 MINOR and 2 NOTE.
**EXCLUDED from the tally by rule 6(e)**: n6 was cut short. The machine's build slot held it up, and the orchestrator asked it to finish before its 20 mutants had run. Recorded all the same. Cause: three local reviewers on one 4-core machine with one build slot, because cloud machines were refused.
PR 10328: both reviewers (p5, v1) got the same "bring it to an end" message at 10:20Z. Whether that truncated either is read from their reports.

PR 10462: fix pass 08:23Z (read by the lane ~08:46Z) to 10:51Z, new head b1af4e3b87. t8 re-reads points 1 to 3 from 10:52Z.
PR 10553 (`ellipse(c, along, a, b)`): single, reviewer d5 again, from 10:35Z at db4468a79f. PR 10480's fix pass sent 09:04Z.

PR 10328: v1 (R2) reported 2026-12-24 ~10:56Z, started ~07:57Z (178.4 min, 148,883 tokens in its last context, 128 tool uses), report bb0031463d on `ovoid/review-spheroid-v1`: NOT-MERGEABLE-AS-IS, 2/8/5, rubric 4/3/4. It says that it was brought to an end early (probes at the other two bands and whole suites per mutant not run), so by rule 6(e) this pair is excluded from the tally as well. Findings held until p5 (R1) reports.

PR 10332: w9's second read at 11:01Z, APPROVE-WITH-FIXES (ee4eaec92): MAJOR settled; 1 MINOR (on main too) and 4 NOTE new. Last pass sent 11:05Z.

PR 10328: p5 (R1) reported ~11:06Z, started ~07:57Z (188.1 min, 223,596 tokens in its last context, 151 tool uses), report 365e3f82e2 on `ovoid/review-spheroid-p5`: APPROVE-WITH-FIXES, 3/8/5, five rubric scores (structure 3, tests 3, docs 3, refusals 2, risk 4). Also closed at the orchestrator's request with work open: excluded by rule 6(e). Blind coding byte 197, odd: A = R2 (v1), B = R1 (p5). Fix pass sent 11:10Z; every MAJOR TAKEN.
Pre-note (orchestrator, unblinded). Bilateral: the two-loop panic (MAJOR both); the poles skipped (MAJOR both); refusals that misdescribe (MAJOR p5; MINOR and NOTE v1); the residual's factor; mutants alive; stale body on main's reds; the mesh refusal with no row. Only p5: the centre at f64; offset_axial's zero. Only v1: the twin; how far the residual is off.

PR 10462's second read: t8 was refused a machine at 10:51Z and 10:53Z, so it was stood down, and a fresh local reviewer (q3, ~11:18Z) reads b1af4e3b87 with t8's report. It is a check of the fixes, and no part of the pair.

(Clock note: the times written above as 11:10Z and 11:18Z were estimates; both were before 11:05Z.)
PR 10328: blind coding done (`pr-10328/coding.md`): tally 0, nine defects bilateral, five with a difference in severity. Unilateral A (R2, v1) 2 MINOR and 5 NOTE; unilateral B (R1, p5) 5 MINOR and 3 NOTE. Both cut short: excluded.
PR 10553: d5 reported 11:04Z, APPROVE-WITH-FIXES 0/4/7 (1b481d9239). Fix pass sent 11:07Z.

PR 10480: fix pass 09:04Z to 11:26Z, eb1a1345e5. d5's second read from 11:32Z.
PR 10355: marked ready 11:06Z at 084047185f.

PR 10332: last pass 11:05Z to 12:00Z, 65de560705. w9 reads line_clear_of and the merge from 12:01Z.

PR 10480: d5's second read 12:12Z (c190dabff3): NOT-MERGEABLE-AS-IS for one sentence of PATHS-DESIGN, the code sound. The orchestrator's adjudication of the first read's M1 rested on two precedents and missed PATHS section 4 item 1 and its Not-yet table (PR 8631): the sentence goes back, and the question is filed. The lift's hole (MINOR) is TAKEN. Sent 12:16Z.

PR 10553: fix pass 11:07Z to 12:25Z, d5864dac68; it waits for PR 10480's head.

PR 10462: q3's read of the fixes, 11:05Z to 12:28Z (83 min, 285,421 tokens in its last context, 41 tool uses), ed94bdb4d2: APPROVE-WITH-FIXES 0/2/4. Both MINORs TAKEN; last pass sent 12:32Z. No part of the pair.

PR 10332: w9's last read 12:36Z (0d8d77071f): APPROVE-WITH-FIXES, one MINOR new (on main too), filed at P1. The row goes to the author for the closing commit.

PR 10480: last pass at fe28e1c1cf (13:13Z), texts read by me (one Not yet asked for in DESIGN's `Path`). d5's last check sent 13:15Z. PR 10553 told to merge that head.
The seg differential: session_01EdpJs73TCf1pw2kUdmH4WY, `ovoid/seg-differential`, dispatched 12:56Z on b1af4e3b87. Its first check: the shared vertex refuses over a box (two causes), `OneCurve` on two halves is not discharged, cost 12 to 150 times seg; 39 pairs that seg meets read as apart, being judged first.

PR 10340: fix pass at f345bb974e, 13:27Z; no answer changed, so no second review. Its row goes on the branch now, excluded by rule 6(e).

PR 10480: d5's last check 13:29Z (4f338b4178): APPROVE-WITH-FIXES 0/1/1. Closing asked; the saved step announced on the PR.

PR 10332: MERGED 13:59Z, f268050575.

PR 10462: last pass 9260f6b234 (14:11Z), its placement read by the orchestrator: right. Waits for PR 10340, then merges main. Row drafted.

PR 10480: MERGED 14:44Z. PR 10340: MERGED 14:46Z (a merge of main at ade6b7aa5c, 3,822 rows at three tolerances).

PR 10553: MERGED.

PR 10614 (ellipse pairs in validation), letter H, tier dual (logged in its row before the draw): byte 60, 2026-12-24T15:05Z, arm OO (R2 a second Opus). Frozen head 3b19c3d020, base 9260f6b234. R1 lane e2, R2 lane n6. Protocol 1a8bbd3642.

PR 10614: e2 (R1) reported 15:48Z, 5f20290865, NOT-MERGEABLE-AS-IS 1/6/8 (dispatched 15:07Z). MAJOR DEMONSTRATED. n6 still runs.
PR 10328: narrow read of the fixes dispatched 15:32Z to a fresh Opus (u3), at 5e75527c1f.

PR 10462: MERGED 15:52Z, d6fd7d16a1.

PR 10614: n6 (R2) reported 15:58Z, a3ff3151d6, NOT-MERGEABLE-AS-IS 2/6/7 (dispatched 15:07Z). Both served by Opus 5.6. Coding byte 74: A = R1 (e2), B = R2 (n6).

PR 10614: blind coding done. Tally 1, from B: the loop with no width (B-M2), kept apart from M1 by the coder and by the orchestrator (another line, an overlap, and the repair of M1 would not catch it by itself). Fair: both briefs were one file, which allowed both to read PR 10651's branch. Fix pass sent 16:03Z.

PR 10328: u3 reported 16:44Z, 2ab25225ea, APPROVE-WITH-FIXES 0/4/4. All TAKEN, 16:46Z.

PR 10651: letter H, tier **dual**, decided 18:25Z before any draw: it now holds the change to the reader (a joint's other root, `joined`) beside the differential, and a wrong silence there passes a wrong profile. It was to be a single review while it held the differential alone.
PR 10743 (the nearly round leg): single, FULL, M; reviewer g8 from 17:43Z. No draw, no row.

PR 10651: byte 196, 2026-12-26T08:45Z, arm OO (R2 a second Opus). Frozen head 929b0f5a22. R1 lane j4, R2 lane s9. Protocol 1a8bbd3642.
PR 10651: both dispatched 2026-12-26T08:46Z, cloud, model opus.
PR 10651: j4 (R1) reported 09:18Z, b6a50eddee, NOT-MERGEABLE-AS-IS 2/6/5 (dispatched 08:46Z).
PR 10651: s9 (R2) reported 09:20Z, 041bd385a3, NOT-MERGEABLE-AS-IS 1/5/9 (dispatched 08:46Z). Coding byte 59: A = s9, B = j4 (R1 is j4). Fix pass sent 09:22Z, before the coding.
PR 10651: blind coding done (A 15 findings, 9 bilateral; B 13, 8 bilateral). M1 bilateral at MAJOR. Tally 1, from B (R1): the reader in space changed (B-M2), DEMONSTRATED, class code: answers of a production reader move, some from sound to refused. The fix pass has a row with B's printed inputs, which also settles the contradiction with A's claim 9.

PR 11524 (the spheroid's tessellation): single, FULL, M; reviewer q2 from 2026-12-26 11:01Z, frozen head 6b663ccc29. No draw, no row.

PR 11541 (the revolve mints a spheroid): letter H, tier **dual**, as its row says since before it was built; logged 2026-12-26 11:24Z, before any draw.
PR 11524: q2 reported 11:42Z, 254615c557, APPROVE-WITH-FIXES 0/3/6. Fix pass sent 11:45Z; the orchestrator reads it.

PR 11541: byte 120, 2026-12-26T11:45Z, arm OO (R2 a second Opus). Frozen head 1e91edbfdf, base 6c04d5376f. R1 lane k3, R2 lane v7. Protocol 1a8bbd3642.
PR 11541: k3 (R1) created 11:45Z, started 11:53Z (container limit); v7 (R2) created 11:45Z, started 12:22Z for the same reason, on the same head and brief. k3 reported 12:29Z, e0f406ac37, APPROVE-WITH-FIXES 0/5/7. v7 still runs.

PR 10743: g8's second reading 12:52Z, 01103fd2ed, NOT-MERGEABLE-AS-IS 1/2/3. F1 (a revolve near a smooth joint) accepted as a limit by the orchestrator: loud, and met by any vertex off its arc. The rest TAKEN, 12:56Z; the orchestrator reads the fixes.

PR 11566 (the spheroid's volume and area): single, FULL, M; reviewer t3 from 2026-12-26T12:54Z, frozen head c887cc660e, base dd477bda3b. No draw, no row.

PR 11541: v7 (R2) reported 12:55Z, 8ef21eea8d, APPROVE-WITH-FIXES 0/7/6. Both in; union of the fixes sent to the lane 12:56Z. Order for the blind coding by one urandom byte: 35, so A = v7, B = k3.

PR 11541: blind coding in, pr-11541/coding.md. Tally 0 (no MAJOR in either).

PR 11566: t3 reported 13:57Z, 4af1bf7454, APPROVE-WITH-FIXES 0/5/7. All TAKEN, 14:00Z. The orchestrator reads the fixes.

PR 10743: fixes of the second reading read by the orchestrator at 31018c63ba, closed, 14:01Z.

PR 11541: fixes of both reviews read by the orchestrator at a26d32f538, closed, 14:06Z; its last runs are out.

PR 11541, correction: the entry above said the fixes were read at a26d32f538, but that commit had been cut off my view. Read whole, with the merge of main, at eae5a16539, 14:15Z; nothing to send back in the code.

PR 10651: fixes frozen at 4f54eab5d0, 14:46Z. Second reading sent to j4 (R1, whose MAJORs were two), 14:46Z; it may read s9's report.

PR 10651: j4's second reading reported 15:16Z, f1f0d36529, NOT-MERGEABLE-AS-IS 1/4/5 (a corner over a box hides a crossing). Fixes sent 15:17Z.

PR 10651: M1's fix read by the orchestrator at c91d3edd81, accepted, 17:55Z; j4 rereads M1 alone (report-3).

PR 10788: b5's second reading reported 17:48Z, caf7e31c47, APPROVE-WITH-FIXES 0/2/5. Fixes sent 17:50Z; the orchestrator reads them.

PR 10651: j4's session could not start (container limit, 17:51Z), so M1's rereading went to a local Opus reviewer who had not seen the PR, 17:53Z, with j4's report-2 and probes. The two entries above carry times a few minutes late: both were written at 17:49Z.

PR 11690 (the readers of the final check take a spheroid): letter H, tier **dual**, as its row says since it was split off; logged 2026-12-26T18:17Z, before any draw. Frozen head a492b6c983, base e5b14b1a2b (branch ovoid/base-readers).

PR 11690: byte 195, 2026-12-26T18:17Z, arm OF. Protocol 1a8bbd3642.

PR 11690: both reviewers were refused a machine at 18:18Z and 18:21Z (container limit). They run as local agents of the orchestrator from 18:24Z, on the same words, each in a worktree of its own: w5 (R1, Opus), m8 (R2, Fable).

PR 10614: fixes of the second reading read by the orchestrator at 0f95ce53b9, accepted, 18:46Z. PR 10788: fixes read at a96799e59d, accepted, 18:43Z.

PR 10651, 19:35Z: the fresh reader of the fixes found no fault in the fix of M1, and one MAJOR of its own: `cut_deep` uses the ends of a touch without naming them about it, so an arc of an ellipse of more than about 5.5 rad loses crossings. The PR is held for it. The orchestrator had read `cut_deep` and missed it.

PR 11690, 19:54Z: the branch moved to 5a2f057e08 (three commits of rows and comments; a hook of the lane pushed them). Both reviewers stay on a492b6c983, in local checkouts pinned there.

PR 11690: R2 (m8, Fable) reported 21:07Z: APPROVE-WITH-FIXES 2/4/8, 27 style; report bf1c96b99f. R1 (w5) runs on. The orchestrator read the verdict and M1 of a draft of R2 before R1 was in; nothing was passed on.

Landed 26 Dec: 10651 (ae202b0306, 21:18Z), 10788 (096921f6a7, 21:30Z), 11741 (rows and text, read by the orchestrator alone, no tier drawn), 10614 (7b3bba818c, 21:44Z).

PR 11690: R1 (w5, Opus) reported 21:54Z: APPROVE-WITH-FIXES 2/5/6; report 6ef84c287d. Findings of both sent to the lane 21:55Z. Coding byte 84: A = R1 (w5), B = R2 (m8). R2's report names a frozen build of its own; w5 says that one of its builds may have killed one of R2's by the memory limit.

PR 11690: blind coding done 21:59Z. Tally 3: A-M1, A-M2 (R1), B-M1 (R2). Fair pair: held.

PR 11541: author's last change (the nearer axis, 69253b5a3d) and the merge of main read by the orchestrator at 6fa20fb18, accepted, 22:44Z. Merged by mistake into its old base, ovoid/ellipse-pairs; PR 11753 brought the same head to main (44d334ab7a). PR 11690 now has main for its base.

PR 11769 (a span's end is not read against its own span): letter H, as its tracker row says since 26 December, so tier **dual**. Written here AFTER the draw, 2026-12-27T00:26Z, against the order of the protocol; the letter itself stood in the row before. Frozen head fa42f40839, base main.

PR 11769: byte 207, 2026-12-27T00:24Z, arm OF. Protocol 1a8bbd3642. Both run as local agents of the orchestrator, on the same words, each in a worktree of its own: r3 (R1, Opus), c6 (R2, Fable).

PR 11774 (a spheroid face of any loops, volume and area): letter H, tier **dual**, as its dispatch said (2026-12-26T22:10Z); logged 2026-12-27T01:11:42Z, before any draw. Frozen head 68ea8f08d9, base main.

PR 11774: byte 111, 2026-12-27T01:11:43Z. Protocol 1a8bbd3642.

PR 11774: g5 (R1, Opus) created and started 01:12Z as a cloud session; z2 (R2, Fable) created 01:12Z, refused a machine (container limit), asked again 01:21Z.

PR 11774: g5 (R1) reported 02:17Z, a908b513dc, NOT-MERGEABLE-AS-IS 3/6/10. Sent to the lane 02:20Z before the other report was in, with the order to push nothing; z2 (R2) runs since 01:22Z on the frozen head and cannot see it.

PR 11769: c6 (R2, Fable) reported 02:21Z, 68e6653034, APPROVE-WITH-FIXES 0/5/7. r3 still runs.

PR 11774: z2 (R2) reported 02:25Z, 375dff07df, APPROVE-WITH-FIXES 1/7/8. Both in; its findings sent to the lane at once. Order for the blind coding by one urandom byte: 221, so A = z2, B = g5.

PR 11774: blind coding done 02:3xZ. Tally 4: A-M1 (R2), B-M1, B-M2, B-M3 (R1); no MAJOR shared. A = z2, B = g5.

PR 11769: r3 (R1, Opus) reported 02:40Z, 010d52770a, NOT-MERGEABLE-AS-IS 1/2/7. Both in. Order for the blind coding by one urandom byte: 216, so A = r3, B = c6.

PR 11769: blind coding done. Tally 1: A-J1 (R1, r3). A = r3, B = c6.

PR 11789 (a plane square to the axis cuts a spheroid, piece 1 of the plane cut): letter H, tier **dual**, as its row and the dispatch said; logged 2026-12-27T02:52:54Z, before any draw. Frozen head 7fbafe10ff, base ovoid/spheroid-kind at b45a151da6.

PR 11789: byte 220, 2026-12-27T02:52:55Z. Protocol 1a8bbd3642. Local agents of the orchestrator.

PR 11789: arm OO (R2 a second Opus). R1 lane n4, R2 lane h7, local agents.

PR 11796 (the plane reader answers corners): letter H, tier **dual**, as its tracker row says; logged 2026-12-27T03:21:14Z, before any draw. Frozen head 166c74468d, base main 76b80b8289.

PR 11796: byte 163, 2026-12-27T03:21:30Z. Protocol 1a8bbd3642. Local agents.

PR 11796: arm OF. R1 lane d2, R2 lane q9, local agents.

2026-12-27 04:17Z: the container restarted; reviewers w5, n4, h7, d2, q9 were stopped and resumed at 04:18Z from their transcripts, worktrees and scratch files kept.

PR 11789: R1 (n4) delivered 05:02Z, APPROVE-WITH-FIXES 0/5/9, 89094866af; 302,141 subagent tokens.

PR 11789: R2 (h7) delivered 05:07Z, APPROVE-WITH-FIXES 0/3/5, 0b7d39b5df. Coding byte 110: A = n4, B = h7.

Correction: h7 delivered at 05:25Z by its transcript, and not 05:07Z.

PR 11769: fix pass frozen at bb647ecf62; R1 (r3) reads the fixes from 07:20Z.

PR 11796: R1 (d2) delivered 07:24Z, APPROVE-WITH-FIXES 0/7/7, dd45e76412. Sent to the lane at once, with the order to push nothing while R2 reads the frozen head.

PR 11796: R2 (q9) delivered 09:32Z, APPROVE-WITH-FIXES 0/5/9, d2fa6c4fb0. Coding byte 97: A = q9, B = d2.

PR 11789: fix pass frozen at 753b6c5804; R2 (h7) reads the fixes from 11:54Z.

PR 11796 stays in its fix pass.

PR 11789: R2 second reading delivered 13:06Z, 0/2/5, dcf1c9d2b8.

PR 11774: second fix pass frozen at 092923ff2f; k6 reads the delta from 13:43Z.

PR 11774: k6 delta reading delivered 14:23Z, 0/2/6, 23ed3fd7e5.

PR 11796: fix pass frozen at 3dcc0edfa1; R1 lane (d2) reads the fixes from 15:08Z.

PR 11910 (a plane cuts a spheroid at any angle, piece 2 of the plane cut): letter H, tier **dual**, as its row and the dispatch said; logged 2026-12-27T15:24:16Z, before any draw. Frozen head b4be91e449, base ovoid/plane-cuts-spheroid at d6b21e8220.

PR 11910: byte 29, 2026-12-27T15:24:25Z, arm OF. Protocol 1a8bbd3642. R1 lane v8, R2 lane y5, local agents.

PR 11796: R1 second reading delivered 17:06Z, 0/2/6, 7fa0e7f1b2.

PR 11910: R2 (y5) delivered 19:00Z, APPROVE-WITH-FIXES 0/8/9, 8b7542ca7f. Sent to the lane at once, with the order to push nothing while R1 reads the frozen head.

PR 11910: R1 (v8) delivered 19:38Z, APPROVE-WITH-FIXES 1/5/5, 079f880435. Coding byte 230: A = v8, B = y5.

PR 11910: coded blind 19:42Z; one tally candidate, R1 MAJOR, counted (row).

PR 11943 (outlines over a box: the ends certified by the caller, a smooth joint's two roots as the joint): letter H, tier **dual**, as the dispatch said; logged 2026-12-27T20:28:05Z, before any draw. Frozen head 5016b6549a, base main.

PR 11943: byte 171, 2026-12-27T20:28:13Z, arm OF. Protocol 1a8bbd3642. R1 lane w3, R2 lane z6, local agents.

PR 11952 (a foot over a box is found from its residual's width): letter M, tier **dual**, as the dispatch said; logged 2026-12-27T21:47:32Z, before any draw. Frozen head 4c15adccde, base main at dab1a49bef.

PR 11952: byte 120, 2026-12-27T21:47:41Z, arm OO. Protocol 1a8bbd3642. R1 lane p7, R2 lane q3, local agents.

PRs 11943 and 11952: all four reviewers stopped by the weekly usage limit at about 22:20Z on 2026-12-27, and resumed from their transcripts at 01:42Z on 2027-01-02, same heads and briefs.

PR 11952: R2 (q3) delivered 2027-01-02T02:47Z, NOT-MERGEABLE-AS-IS 1/3/6, b2787d0074. Sent to the lane at once, with the order to push nothing while R1 reads the frozen head.

PR 12425 (a spheroid face's area and volume carry their rates at a dual; P0): letter H, tier **dual**, as the dispatch said; logged 2027-01-02T03:09:50Z, before any draw. Frozen head 1364ca2c73, base main at 7be8f2974d.

PR 12425: byte 152, 2027-01-02T03:10:01Z, arm OO. Protocol 1a8bbd3642. R1 lane t6, R2 lane m2, local agents.

PR 11952: R1 (p7) delivered 2027-01-02T03:27Z, NOT-MERGEABLE-AS-IS 2/3/5, 79a02f121a. Coding byte 69: A = q3, B = p7.

PR 11952: coded blind; no tally candidate by the words of the rule (the foot lost is in both; the other foot is a MAJOR of R1 and a MINOR of R2).

PR 11943: R2 (z6) delivered 2027-01-02T03:34Z, NOT-MERGEABLE-AS-IS 3/8/7, 5ad40c2ffb. Sent to the lane at once, with the order to push nothing while R1 reads the frozen head.

PR 12425: R1 (t6) delivered 2027-01-02T04:31Z, APPROVE-WITH-FIXES 0/5/8, 99f0041f7b. Sent to the lane at once, with the order to push nothing while R2 reads the frozen head.

PR 12425: R2 (m2) delivered 2027-01-02T04:46Z, APPROVE-WITH-FIXES 0/4/9, 2472a7c8ce. Coding byte 170: A = t6, B = m2.

PR 12425: coded blind; no tally candidate (no MAJOR in either report).

PR 11910: fix pass frozen at 849dd999e8; one reviewer (n9, opus) reads the fixes alone, from 2027-01-02T04:59Z.

PR 11943: R1 (w3) delivered 2027-01-02T05:33Z, APPROVE-WITH-FIXES 0/5/6, 0c93422e80. Coding byte 18: A = w3, B = z6.

PR 11943: coded blind 2027-01-02T05:37Z. One candidate by rule 6(a) to (d), R2 MAJOR 1 (the lint is red), not counted: the outage of 2026-12-27 to 2027-01-02 interrupted both reviews, and rule 6(e) excludes an interrupted pair by its words. The pair of 11952 is excluded for the same reason (it had no candidate).

PR 12425: fix pass at dae3c90219; one reviewer (b5, opus) reads the fixes alone, from 2027-01-02T06:47Z.

PR 11952: rework at 00513850f9; one reviewer (d8, opus) reads it alone, from 2027-01-02T07:08Z.

PR 11910: the fixes read (n9) 2027-01-02T07:10Z: APPROVE-WITH-FIXES 1/4/6, 70a6a20022.

PR 12425: the fixes read (b5) 2027-01-02T07:48Z: APPROVE-WITH-FIXES 0/4/10, 1fd64e80f8.

PR 11943: fix pass at 8f46a32e47; one reviewer (g7, opus) reads the mends alone, from 2027-01-02T08:03Z.

PR 11952: the rework read (d8) 2027-01-02T08:28Z: NOT-MERGEABLE-AS-IS 1/5/5, 3767d8345b (a cost on long splines).

PR 12425 landed 2027-01-02T08:49Z (7bb182d947), its row with it.

PR 11910 landed 2027-01-02T09:56Z (75ae0b7e7e) and PR 11952 after it (dd113ab36e), each with its row.

11943 fix pass read by one (Opus, g7, 4c9b8bc891): APPROVE-WITH-FIXES 0/2/6. No draw.

PR 11943 landed 2027-01-02T11:32Z (28c3ef3179), its row with it.

PR 12452 (an ellipse corner over a box is asked of its spans first): letter M, tier **dual**, as the dispatch said; logged 2027-01-02T13:11:14Z, before any draw. Frozen head cc3d6772c6, base main at 28c3ef3179.

PR 12452: byte 20, 2027-01-02T13:11:23Z, arm OO. Protocol 1a8bbd3642. R1 lane r1, R2 lane h8, local agents.

PR 12453 (a bound left out of a dual carries its rate; P1): letter M, tier single, one Opus reviewer (s6), no draw. Frozen head 651cfbf8bd. 2027-01-02T13:44Z

PR 12459 (a spheroid against a plane wherever a sphere, piece 3): letter H, tier **dual**, as the dispatch said; logged 2027-01-02T14:38:40Z, before any draw. Frozen head d4309f4aaa, base main at dd113ab36e.

PR 12459: byte 191, 2027-01-02T14:38:52Z, arm OF. Protocol 1a8bbd3642. R1 lane f3, R2 lane v2, local agents.

PR 12471 (two lines are parted by the sides of their ends; before the switch, P0): letter M, tier **dual**, as the dispatch said; logged 2027-01-02T15:58:23Z, before any draw. Frozen head 01b2a0b6bf, base main at 431b877c07.

PR 12471: byte 173, 2027-01-02T15:58:40Z, arm OF. Protocol 1a8bbd3642. R1 lane k4, R2 lane j7, local agents.

PR 12474 (the subdivision stops sooner): letter M, tier single, one Opus reviewer (x3), no draw. Frozen head 6a79578bc1. 2027-01-02T16:23Z

PR 12453: s6 delivered, APPROVE-WITH-FIXES 0/6/5, edcc803b2b. 2027-01-02T16:25Z

PR 12471: the author reported at 2027-01-02T16:55Z, while both reviews ran, a defect of the frozen head (a shared corner is cleared by the longer leg`s far end, so a short leg folded back within the band is told clear). Not told to the reviewers; the head stays frozen.

PR 12452: R1 (r1) delivered 2027-01-02T17:39Z, APPROVE-WITH-FIXES 0/3/8, b9dd55c6e2. Sent to the lane at once, with the order to push nothing while R2 reads the frozen head.

PR 12474: x3 delivered 2027-01-02T18:40Z, APPROVE-WITH-FIXES 0/5/7, 1a076d33ff.

PR 12453 merged 2027-01-02T18:46Z (892a302a8e), check, demos, gates clean at da26778777.

PR 12471: R1 (k4) delivered 2027-01-02T18:51Z, NOT-MERGEABLE 1/3/2, c25759957f; it found the defect that the author knew of. Sent to the lane at once; nothing pushed while R2 reads.

PR 12459: R2 (v2) delivered 2027-01-02T19:33Z, APPROVE-WITH-FIXES 0/6/6, 73c9defa1f. Sent to the lane at once; nothing pushed while R1 reads.

PR 12452: R2 (h8) delivered 2027-01-02T19:46Z, APPROVE-WITH-FIXES 0/5/5, 128f4382a1. Coder byte 189: A=R2, B=R1.

PR 12452: coded blind, no candidate in the tally. Coding, A and B in pr-12452/.

PR 12471: R2 (j7) delivered 2027-01-02T20:26Z, NOT-MERGEABLE 1/5/5, e0f1718123; it found the same defect. Coder byte 56: A=R1, B=R2.

PR 12471: coded blind, no candidate in the tally (the one MAJOR is in both). Coding, A and B in pr-12471/.

PR 12459: R1 (f3) delivered 2027-01-02T21:00Z, APPROVE-WITH-FIXES 1/3/5, 9b7897545d. Coder byte 209: A=R2, B=R1.

PR 12459: coded blind; one candidate, R1`s MAJOR (unilateral unless one census repair mends R2`s NOTE 3 too: decided when the cause is known). In pr-12459/.

PR 12474 merged 2027-01-02T21:55Z; check, demos, gates clean.
