# The chart-region door's P0, the fix pass

Report: `briefs/reports/review-loop-that-winds.md`; its probes and tables on `scalar/review-loop-that-winds` @ `7d78f06379e` (`crates/sweep/tests/loop_winds_review.rs`; its `chart_region.rs` is instrumented, take none of it). One PR for both causes. You may push to `scalar/an-open-loop-bounds-no-chart-region` again.

1. **The seam gate on every closed channel** (finding 1), as my message of 07:21Z has it, point by point: one exhaustive match over the surface's kinds, the greatest arm as the lever, the count of what refuses that did not. The tables in the report are the test: every one of them reads 0 wrong `Empty`, the whole torus, the ball with its poles and the cone to its apex among them. **Settle the closed spline wall**, which the report did not (its probe did not end in 115 s: take fewer trims). A hull over a period, where one face lies about a pole or an apex, is worth a look of its own: 88 and 96 wrong there.
2. **`ShortLoop` and `LoopWinds`** (finding 2): the row `work/standing/chart-region-short-loop-mixes-a-periodic-wrap-with-a-collapsed-loop.md` asks for this split. Cite it, close it if nothing of it is left, and correct the three texts that still give the wrap to `ShortLoop`. Say in the body that a level rim that winds is a limit now and was an abort, and what `ends_the_question` does with it.
3. **Rows for the mutants** (finding 3): a cone band with no seam; a level rim. And for the seam gate, one row for each kind (cone, sphere, torus in each channel, spline), each red if that kind's arm says that it is not closed.
4. **The work row** (finding 4): what `one_record_overlap` said nothing of, with the numbers. It carries both causes, with the tables' wrong counts on main.
5. The body: the right answers that are lost (finding 5), and that `offc_r1_probes` is a repair of what PR 10970 broke (finding 6).
6. Style S1: the comment at `seam_gate` names another gate as the reason to do nothing. **Grep `topo` for that class** ("refused at", "refused by", "cannot reach", "never reaches", "other kinds"), and check each against what that gate does now. List what you find; mend here only what this door reads.
   S3: `Lift::closes_in_chart()`. S4: the doc says what the two bodies read.

Then the head to me. The reviewer runs the tables again on it and reads the seam gate; the fast sets of `topo` and `sweep` are yours, at the same head.

## Added at 07:58Z, from the reviewer's addendum (end of the report; probes at `7b27e08809f`)

- **The rows' severity.** No body passed a gate by the wrong `Empty`. `finish` refused a **true** record as `StaleContactDeclaration` in 390 of 390 ring-in-its-cavity poses, a torus with ordinary seams. Say both on the row, and take one such pose as a row: the true record is accepted, or refused by a refusal that says what was not read.
- **What saved the rest is one finding that read none of these pairs**: the cross-solid backstop's second arm, `CensusUndecidable` ("they touch at a curved face or edge, …"). Whoever builds that reading takes the net away. Say so on the P0 row, and in one sentence beside that arm, so that it is found from there.
- The closed spline wall reads no wrong answer at plain cuts: 20 pairs `ChartDivergence`, 5 `NonPlanarTrim`. The gate still names the kind, as closed.
- Against the mend: `h_ring` and the `a_`, `a2_`, `a3_`, `a4_`, `b_` tables. `h_ring` only prints, so its counts are read.

## Added 2026-12-25 10:41Z: the last pass, from the review of `175d14e5763`

Reports: `briefs/reports/review-pr-11058-delta-1.md` and `-2.md`; rows on `scalar/review-loop-that-winds` @ `a427dc73005`. The gate held against everything that the reviewer tried. What is owed before the merge:

1. **The donut row is red, and it is the pose** (`a_true_record_of_a_pad_on_a_notched_donut_is_unread_and_not_stale` gets `Ok(PositiveArea)`, the right answer: donut and pad are drawn on one branch there). Put the notch over x < 0, y > 0, its z range as it is, with your pad where it is: `SeamBranch` now, and a wrong `Empty` with the tube's channel taken out of the gate. A pad or a notch over x > 0, y < 0 refuses by the other channel, so the row would not hold the tube's. The reviewer asked the door only, so run it through `finish` too.
2. **The advice of `SeamBranch` is false where the seam is not an azimuth's** (`validate.rs`, `classify_chart_region`: "turn one part a little about its axis"). The tube's seam of a torus does not move with that turn, nor does a closed spline's. This PR brings the advice there, so it goes in this PR: the refusal says which channel it is of, and the turn is offered only where the channel is the angle about the surface's axis. Elsewhere the ending is `NOT_YET_ENDING`, which exists: **no new wording**. Keep the first sentence ("the contact straddles the seam of a round surface…") as it is. The at-rest standing follows the ending, as the rows that pin the two together ask.
3. **The body**: both causes, the seam gate, and the right answers that are lost: `PositiveArea` for 16 pairs on the drum and 20 on the cone band; the pairs truly apart that read `Empty` and refuse now, a pad **inside** the notch of a one-face donut among them (3 of 3). Say also that a level rim's wrap was an abort and is a limit, so `ends_the_question` does not stop there any more.
4. **The row in `work/charttail/`** (a pair across a seam is unread): add the two everyday poses, a ring at rest in its groove (426 of 432 refuse) and the pad in the notch, and band it **P1** for them (verb breadth beyond the everyday shapes).

Not asked: the gap between `spline_net_closes` and `spline_net_opens` (one evaluation asks both at one band). The rest of a torus read as its hole is unit 5's.

Then the changed rows with their mutants, `topo`'s and `sweep`'s fast sets at the head, clippy, the gates, and the head to me. I read the delta and merge; there is no second review.
