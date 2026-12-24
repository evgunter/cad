# Review of PR 10287 at da6a1fa8dd: APPROVE-WITH-FIXES

The rule does what it says: no draw of mine loses a crossing through the counting. There is one MAJOR, which is on main too and does not block the merge: a separate way for two coplanar circles to answer `Ok` with crossings missing. The other findings are a new kind of needless refusal, a cure for claim 7 that does not work when tried, and gaps in the rows.

Rows are on the review's own branch: `curve_pair/one_root_review_rows.rs`, five rows, two of them red at the head. My draws are beside them as `one_root_review_draws.rs.txt`.

"Main" below is main's counting put back by a switch in the head's code. On #10191's 17,000 draws it gives your numbers exactly (156 missing, 16,037 refused), and the head gives 0 and 15,353.

## Findings

**MAJOR 1 (demonstrated, sure; on main too): two closed circles that cross twice read `Ok` with no meetings, in one order.**
- The pose: a 5 µm circle on the rim of a 1 m circle, leaning 0.18 mrad, so within 0.9 ε of its plane. Large first gives `Ok(2)`, small first gives `Ok(0)`.
- By inspection, the cause is `pose.rs:2483`. `coplanar_circles` drops the centres' offset along the FIRST circle's axis. The arm needs only one of the two swings to read zero, so with the small circle first, 1 m is shortened by about 16 ε and both roots are placed off the large circle.
- It needs roughly D/r² &gt; 2e10 per metre at the default band, so it is not an everyday pose. It came up in 2 of 76,000 of my draws.
- It falsifies claim 1 as worded, and it needs a tracker row.
- Row: `a_small_leaning_circles_two_crossings_are_said_in_either_order` (red).

**MINOR 2 (demonstrated, sure; new here): two touching circles whose planes lean apart now refuse, where main answers 2.**
- `pose.rs:2514` adds the slant's greatest value over the whole circle to the extreme. In my row the circles part by nothing at the touch and by 1.6 ε across the circle, so the touch is not proved, the reflection is offered, and the pair refuses on `MeetRead::Stretch`.
- The band does not leave this undecided: the reading is weak. The body lists only the in-gap kind and leaning lines. 2 of 40,000 draws hit it.
- Row: `a_leaning_circles_touch_beside_two_found_ends_leaves_nothing_owed` (red at the head, green on main's counting).

**MINOR 3 (demonstrated for one implementation, likely in general): the filed row is not the cure of the other order.**
- I joined a span's two ends in `run_from`. `meet` then reads the short arc as one meeting in both orders, but `short_arcs_at_a_crescents_tip` and `review3` stay green unchanged. Plate first still refuses `BoundaryMeeting`, now on another edge: `SpanRead::PastReachStraddle`, a line against the hole rim's long arc, with nothing found.
- The filed row also seems to name the wrong pair. The union's margin matches a LINE of 3 µm (its length is the boss arc's chord) against a 3 µm piece of the hole's rim. The boss's short arc against a rim with a vertex at the touch, as in this pose, already reads `Ok(1)`.
- So the body's "is its cure" and the row's "Closes when ... refuse alike" need correcting.

**MINOR 4 (demonstrated, sure): the green mutant can be killed, and the question costs refusals at the default band.**
- Killed by `a_near_miss_short_of_a_lines_end_is_not_passed_over`, at K = 2.335: the line passes 2.31 ε off, then ends 2.37 ε off, past the band. The head refuses; without the question it answers 1.
- At K = 10 I think the question is not needed (by argument, likely). A level line's height varies by at most about 2 ε over its span, so an end that cuts off a near miss stays in the gap and is held.
- Measured at K = 10: without the question, all 28 leaning reads go back to main's answers, refusals fall from 15,353 to 15,285, and nothing goes missing. The same held on 12,000 leaning draws of mine at each of K = 2.35, 3 and 10.
- So those 28 refusals come from a weak reading, and not from the band.

**MINOR 5 (demonstrated, sure): two mutants of mine are green in the PR's rows.**
- Asking only the line's end, and not the arc's (`past(b, mirror)`, `pose.rs:1894`). Killed by `a_reflection_past_an_arcs_end_is_not_owed`.
- Comparing the first meeting with the second alone. Killed by `three_ends_at_two_roots_leave_none_owed`.
- Comparing with the last alone is also green, and I have no small row for it. It changed 3 of 18,000 reads, each an answer turned into a refusal.

**NOTE 6 (demonstrated, sure): plain run and box can take different roads and leave different records.** In 14 of 10,000 box reads the box answered with nothing open, and its record differed from its middle member's at `TouchZero` or `RootSide`. The count of meetings never differed. It is the same class as the pinned `both_runs_leave_one_record_beside_the_crossings_threshold`, but the PR does not mention the new places.

**NOTE 7 (measured, sure): the six refusals you did not work out are C5's.** All 25 draws behind the 50 reads have the curves between 1 and 10 ε apart between two meetings.

## The claims
1. False as worded, by finding 1. Through the counting it holds: 0 missing in 76,000 draws of mine (sizes 1e-6 to 3e3, ellipses to 1000:1, ends near both roots, nearly closed arcs, leaning lines). Main's counting loses 475 reads in the first 40,000.
2. Holds. A found end up to ε off its root is still on that root's side wherever the extreme is past the zero. Comparing with the first alone is enough at `f64`. Over a box it can only offer too much (inspection).
3. Holds for flat pairs. Too weak for leaning circles (finding 2).
4. The steps hold, and an end that cuts the stretch is within the zero of the other span, by continuity. See finding 4 for the question itself.
5. No member's count disagreed with its box, and `RootSide` was never left open on an answer, in 13,000 boxes. Records can differ (finding 6).
6. The 50 are right. The 28 and the leaning circles are weak readings. I met no everyday pose among them.
7. The `sweep` rows pin what happens, and main's counting turns `short_arcs` red. `review3` passes under main's counting too. The cure is wrong (finding 3).
8. Nothing missing in 12,000 draws across planes (lines and circles, tilts 1e-3 to 1.57) and 12,000 nearly coaxial circles. Two ellipses were driven only by #10191's draws.
9. The body's mutants go red as stated, except that "two found leave none owed" reddens five rows, not four. I did not split "not only where the pair is flat" from the rest.

## Style
- **Stale pointer** (sure; matters most here): `pose.rs:2897` says a distance's extreme "escalates ([`owed`])". `owed` no longer reads extremes; `all_roots` does.
- **Two spellings of one question** (likely): `in_zero` (1961) and `Slant::within_zero` (2030) both prove "this distance is within the zero" on `TouchZero`. They differ only in what a failure leaves on the log, and neither says so.
- **A name that misleads** (sure): `touch(mirror)` (1894) asks nothing about a touch. The closure is `in_zero` of the gap at an angle.
- **"Nothing owed" has three spellings** (likely): an early `Pose::Generic(Vec::new())` for a touch, another for a reflection past an end, and `Owed::Neither` turned into `Cross(Vec::new())`. `Owed` reads as the whole answer and is a third of it.
- **The ripple argument is hard to check** (likely): `pose.rs:658-664` packs it into five sentences with no inequality, unlike its neighbours. "Hardly moves" is not a bound. It took me longer than the code.
- **The reader-door reason is out of date** (likely): `pose.rs:1943` still says "whether a found meeting is all of them", but `first_road` now also reads a parameter's place on a span.
- **Stale row doc in a paragraph this PR edits** (sure): `a_closed_conic_in_the_partners_face.rs:2491` says `CurveMeeting`; the pose gives `BoundaryMeeting`.
- **`found_run` is now inside the touch's question** (unsure): the body says so and keeps it. That is a second mechanism with no scheduled removal.

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 only for `pose.rs`; Q8 for `pose.rs` and `curve_pair.rs`.

## What I ran
- **Measured:** the draws above; #10191's 17,000 at seed 1 under the head, main's counting and finding 4's mutant; 13,000 boxes over 3 seeds; `found_meeting_rows` under 14 mutants; my five rows; the two `sweep` tests under the head, main's counting and the joined ends.
- **Inferred:** the K = 10 argument in finding 4, and the general form of finding 3.
- **Not run:** `carrier_cross`'s new row (read only), the turned twin, the suites you listed, the gates, clippy on my rows.

## Ratings
- **Idiom and structure: 4.** `Owed` names the rule well; the early returns around it blur it.
- **Test quality: 4.** Each main branch has a row that goes red; the arc's end and a third found end had none.
- **Honesty of docs and comments: 4.** The numbers reproduce exactly and the green mutant is disclosed; the filed row's cure was stated without being tried.
