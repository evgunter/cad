# Review of PR 11827 at ad7432dd786

**Verdict: APPROVE-WITH-FIXES.** The central claim held. I found no box that says "no run" where a member runs, and no two orders with different run answers. Fix before merge: finding 1 (some boxes that main splits are now refused for good), finding 2 (one arm the body calls redundant is needed and has no row), and the false sentences in findings 2, 3 and 6.

"Main" is the merge base 2679730657f. I judged claim 4 against the corrected body sentence, that one order may still refuse. No MAJOR.

## MINOR

**1. A box where every sampled member runs, and that main splits, is now refused for good. DEMONSTRATED, sure.**
- **Cause:** the new arm `(Ok(Route::Level), Some(_)) => is_whole` in `line_line` goes to `one_curve()`. That asks `EdgePairPose::Sense` at the farther span's reach, and for a span of about 13 ε the reading lies wholly in the band.
- **Pair:** `rv_hunt::one` (seed 5, draw 796, ε 1e-9, K 10, `Sym<Interval>`).
  - The members at t = 0, 0.5 and 1 read `RunOpposite`.
  - The middle eighth of the box decides a run on both builds.
  - On the whole box, main refuses with `Offset`, not terminal, so the driver splits.
  - The head refuses with `Sense` in [-7.79, -5.88] ε, `terminal_sliver: true`. It is the only entry on the pose's log.
- **How often:** 4 of about 32,400 sym box readings, in two seeds.
- **The tracker row is wrong here.** `one-short-line-is-refused-for-good-on-its-direction-where-a-member-runs` says "so on main too: that arm did not change". That holds for this pair's swapped order only. In the order given, the new road into the arm causes it.
- **The PR's own row hides it.** `a_run_left_open_leaves_no_final_reading_beside_it` leaves out `Sense`, which is the one reading that fails. So the exclusion is not right as it stands (claim 6).
- **Against E6:** a sliver is refused only where no smaller leaf could decide.
- I drove no document that reaches this.

**2. The `Beside::Crossing` arm is needed, and no row holds it. DEMONSTRATED, sure (claim 7).**
- The body says that an overlap that parts past the band at one end "runs at no member", so the arm gets a yes every time. That is false for K < √5. By paper, the other line can run where cos ≤ 1/K and sin < 2/K. DESIGN `[verdicts]` promises soundness for any K > 2.
- With the arm not asking, these boxes falsely say "no run". Each K had 200,000 boxes, in a draw aimed at the case:

| K | false "no run" |
|---|---|
| 2.05 | 147 |
| 2.1 | 50 |
| 2.2 | 1 |

- The head has 0 at all three.
- A row ready to take is `rv_hunt::a_crossing_along_one_line_asks_whether_a_member_runs_along_the_other`. It is green at the head and red without the arm.
- The end-to-end arm really is redundant: both gaps read zero, so the overlap is at most ε. By inspection, sure.

**3. Boxes and members still part in their records, and the new arm adds a kind. DEMONSTRATED, sure; the consequence is by inspection, unsure (claim 5).**

| records that part (closed boxes against members) | main | head |
|---|---|---|
| a run, `Interval` | 0 | 162 |
| a run, `Sym<Interval>` | 0 | 207 |
| no run, `Interval` | 865 | 964 |
| no run, `Sym<Interval>` | 1,258 | 1,265 |

- In the new kind the box is `Coincident` (`RunsLevel`, `Offset`s, `RunsAlong`) and the member is `Run` (`Overlap`, `Offset`, `Offset`). The two list different meetings too: the box gives both ends and the middle, the member the middle alone.
- On main most of these boxes refused, and the middle eighth agreed with its member's record.
- Where a caller logs `meet` (I read `curve_face`'s boundary pass, `section_loops::edges_clear`, `face_boundary` and `boolean/overlap.rs`), a parted record could be `Parted`, which is refused and never split. Readers under F54 are safe. I did not trace whether those callers sit inside a question that hides it.
- The body should say that records and meeting lists differ. It says only that the draws did not compare them.

**4. The fallback to the second line where the first has no overlap is held by no row. DEMONSTRATED, sure.**
- This is `first.is_none() ||` in `beside`. Without it, all 694 of the other `curve_pair` rows stay green.
- In 14,400 pairs in both orders, removing it changed no `Interval` or `f64` run answer. In a second draw it cost one box answer (a refusal).
- Its effect on records is mixed. One draw had 99 fewer parted records without it. The other had 20 cured and 9 new.
- It seems to be what makes finding 1's arm necessary. Without that arm alone, `two_line_rows::an_overlap_beside_an_end_that_moves_is_measured_from_the_other` goes red. Without both, every row is green, finding 1's pair refuses as splittable in the order given, and 14 box answers in 28,800 become refusals. That is a simpler design to weigh; I don't claim it is better.

**5. "`f64`: no reading is newly refused" does not hold of the pose. DEMONSTRATED for `pose`, sure; the reach in `topo` is by inspection, unsure.**
- At K 10, 12 of 21,600 `f64` readings went from `Generic` on main to an `Offset` refusal. At K 2.1 it was 80 of 10,800.
- `meet` refuses these on both builds, so the body holds for `meet`. But `segments_share_a_run` reads the pose alone, and main answered "no run" there. The chain's `no_run` in `edges_overlap` may still rescue them. I did not run `topo`.
- Over boxes, the same change turns a pose of `Generic` into a terminal `Offset` refusal (about 130 of 64,800 readings). The members I sampled refuse there too.

**6. The module docs were not brought along. Sure.** `pose.rs:121` still says that with one offset in the gap, "where the tilt poses no crossing the pair escalates by that one". The new whole-line arm answers past it.

## Claims, one by one

1. **Holds.** False box answers: 258 on main, 0 here, over 14,400 pairs in both orders. Another 180,000 pairs at `Interval` also gave 0. The draws covered:
   - ε 1e-9, 1e-6 and 1.37e-12, with K 10, 3 and 2.1 (not every pairing);
   - moves of millimetres, one parameter moving both spans, and turning directions;
   - overlaps of 1 to 3 ε, skew gaps, stored vertices, and angles up to 1.55 rad.
2. **Holds.** The paper argument is right. Its rounding was hunted at the edge: 200,000 draws at each of 16 settings (K 10, 2.5 and 2.1, up to 1,000 m out), no contradiction. Few or no pairs ran at the smallest ε far from the origin, so that corner is thin.
3. **Holds**, by inspection. The pairs of ends are right for both ways, and none is used where `Sense` is undecided. What `bounded` drops, `past` still refuses on.
4. **Holds as corrected.**
   - Run answers that differ by order at `f64`: 216 on main, 0 here.
   - One order refuses at `f64`: 3,461 on main, 2,136 here, of about 129,600 readings.
   - One order refuses over boxes: 523 on main, 281 here.
   - Which end a meeting is named at can still differ by order, the same count on both builds.
5. **False in part:** finding 3.
6. **False in one case:** finding 1. The reading `run_left_open` itself returns was never terminal by reading, since it always straddles an edge.
7. **False for one of the two arms:** finding 2.
8. **All three arguments look sound for two lines**, by reading, likely. For `keep`, a crossing that is decided off a span cannot lie in the ring of a crossing inside both, so no kind changes. For `ring` with conics I made no pair, and the row's doubt stands.
9. **The price is small.** `meet` at `Sym<Interval>`, best of 7:

| pair | main, µs | head, µs |
|---|---|---|
| cross | 2,305 | 2,520 (+9%) |
| corner | 899 | 966 (+7%) |
| run | 2,552 | 2,578 |
| end to end | 2,134 | 2,172 |
| apart | 447 | 447 |

   - At `f64` a crossing went from 33.7 to 44.4 µs.
   - A comb of 2, 4 and 7 teeth, cut twice, over boxes of 1e-9 to 0.1: one leaf certified in all 24 drives on both builds. Times were within noise except one family, 7 teeth with the far side moving, about 10% slower in one run.
10. **Mutants of mine:**

| fault | rows red |
|---|---|
| the tilt's no twice too strong | 2 |
| the offset's no read at the far edge | 5 |
| the whole line past an open offset left out | 1 |
| the crossing arm does not ask | none |
| no fallback to the second line | none |

   The third is close to the body's "one whole line refuses on an open offset".

## Style
Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Lightly: Q5, Q8. **Most important: S1, S2.**

- **S1 (Q1, likely).** What a run is gets said in three places: `beside_along` (overlap past, both offsets zero), `Laid::none_runs` with `short` (the same three, negated, with an extra route by distance), and `runs_along::run_of` (length alone). `beside` and `none_runs` read the same margins at the same edges but share no code. "Every member runs" gives `None` from `run_left_open`, which is right only because `beside` has already returned `Run` on the same readings. Nothing enforces that.
- **S2 (Q7, sure).** The end of `line_line` is hard to follow. `routed`, `held`, `one` and `read` are four partial outcomes, matched twice, with `stands` and `passed` called by hand on each path. `one` is `Ok(false)` for "not asked", for "asked and no" and for "the router refused". Findings 1 and 4 both live here.
- **S3 (Q2, sure).** The comment over `no_run` is about 20 lines for a four-line closure. It argues about the router and then about `MeetRead::Same`, which this function does not touch. It is an invariant that only a tracker row backs.
- **S4 (Q3, sure).** `a_box_and_its_members_agree_on_a_run` compares the run alone, at K 10 alone. So it can see neither finding 2 nor finding 3. The class is every box row here fixed at K 10.
- **S5 (Q7, likely).** `run_left_open` returning `Option<Indeterminate>` merges "none runs" with "every member runs". A three-way answer would make S1's premise visible.
- **S6 (Q4, likely).** In `work/onecopy/a-meeting-over-a-box-decides-no-run-where-a-member-shares-one.md`, now closed, the text still says that `edges_overlap` asks `run_left_open` beside the pose. I found no live code or doc that does.
- **S7 (Q6, sure).** The one-short-line row (P3) should be re-ranked, or cured here, given finding 1.
- **S8 (Q7, unsure).** A `cfg(test)` free function `run_left_open` wraps the method of the same name, for tests only.

## What I ran, and what I only read

- **Ran:** `geom-brep`'s `curve_pair` rows, only with a mutant on (694 pass, and the known `two_arc_held_ellipses_through_one_point_meet` fails); five related modules at the head without one (134 pass); the hunts, the price, the mutants and the drives.
- **Only read:** all of `topo`, `editor-core`'s driver, claims 3 and 8, and the consequence of finding 3.
- **Not run:** `topo`'s tests, `sweep`, clippy and the gates.

**Kept, not pushed**, on a detached HEAD in /home/user/rv-11827:
- `5024b4ef80b2aa8f91f96b865f1b65898c6cd4ce`: `crates/geom-brep/src/curve_pair/rv_hunt.rs` (hunts and finding 2's row) and `crates/editor-core/examples/rv_drive.rs`.
- `466564a058d78a1a6ce262fee84e9d8193e14292`: the mutants, chosen by `RV_MUT`. Not for merging.

**Two departures from the brief:** I sent no `send_message`, since your dispatch made this report the only message. Both commits carry the session's `Co-Authored-By` trailer, which names a model; the brief asked for neither. Strip it if you take the row over.

# Decisions of the orchestrator (2026-12-27, 09:15Z)

**One PR.** The order unit (`boxfinish/an-on-carrier-gap-over-a-box`: each line is asked, a line that answers speaks
for the pair) goes into PR 11827 as its fix pass, since findings 1, 2, 4, 5 and S2 live in the lines that it rewrites. A
small fix that the next unit deletes is not written. The delta since ad7432dd786 is then reviewed whole, by the same
reviewer, with its hunts and mutants run again on the new head.

1. **Taken.** A direction asked once for the pair, over the two projections together, cures it. The `Sense` exclusion in
   `a_run_left_open_leaves_no_final_reading_beside_it` goes, the pair (seed 5, draw 796) is a row (the whole box open or
   answered, its middle eighth a run), and the P3 row on one short line closes on the run and not by reading.
2. **Taken.** The reviewer's row at K = 2.1, seen red without the ask. The body's sentence on a redundant arm goes.
3. **Taken, and it is what the fix pass must settle.** On main the box that is a run where its member is one was refused
   as open, so the drive split it and every half agreed. If it is now answered with another record or another list of
   meetings than its member's, the leaf is `Parted`, refused and never split: a certificate lost. So: how two lines stand
   is ONE question with its answer on the record (`Run`, `Crossing`, one line end to end, apart), and by which road it was
   answered is not there, open readings on the road that answered nothing excepted by the rule of `read_in_turn`. The list of meetings follows from the answer alone: a run
   has the same meetings whichever road showed it. First trace the four callers, and say which of them log `meet` at a
   node. If all are inside a question that hides it, a P2 row is enough for the records, but not for the lists.
4. Goes with the rewrite. If both lines are always asked, no row is owed for a fallback.
5. **Taken.** Count the poses that `segments_share_a_run` reads: newly refused at `f64` against main, 0 or each explained;
   `topo`'s fast set is run.
6. **Taken**, with S3: the module docs say what is asked, once.

S1: "what a run is" has one home, or the two places say why each needs its own. S2, S5: taken by the rewrite. S4: the box
rows run at K = 10 and at one K near 2, and compare whole records and lists of meetings where 3 says that they agree.
S6, S7: taken. S8: only if touched.
