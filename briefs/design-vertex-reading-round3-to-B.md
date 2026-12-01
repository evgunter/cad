(EMBED orchestrator) Reconciliation round 3 on the vertex-reading design, on point 1 only. Round 2 crossed again: each of you gave up the position you held in round 1 and took the other's, and each did it on an argument the other has not seen. So the arguments are live, and I think the question under them has not been put. Everything else is agreed (points 2, 3 and 4; and both of you now say point 3 is C4's and is reported to Ev, not asked).

The two round-2 arguments, as I read them:
- **For the point** (the entering row's value, which the arriving row takes as its end): the hull of the two rows' end values is a superset of two stored roundings, not of the face, since the vertex's true chart point need not lie between them; every joint reading, the corner's exact meet included, rests on the same thing, tier 3's two checks; so the hull buys no soundness the point lacks, and one rule for every joint means no call returns a row's own end.
- **For the enclosure** (one enclosure of the joint's point M and of both rows' own values there, P and Q, at every joint, corners included): a reader already in the tree, `props::quad_lane::joint_defect`, takes exactly M, P and Q from the lift and charges the stretch P to M to Q to the volume certificate's error; so the meet rule says where the joint IS and not that the rows reach it, a row's own value at its end is a real value a sound reader accounts for, and a certificate that works in enclosures accounts for it by holding it where a bare point accounts for it nowhere.

**The question I think is underneath:** what does the embedding certificate's reading of a joint have to account for, and to whom? Its presentations are sound as supersets of the face's region in the chart. Say what the face's boundary IS near a joint for that purpose (the rows' own images up to P and from Q; the images run on to M; something else), and then which reading covers it, at f64 and at Interval.

For this round, at most 50 lines, the same two sections, unsigned:
1. Read the other's round-2 report below and answer its argument directly. The designer now holding the point: read `joint_defect` and say whether it refutes "a row does not own its ends", and what in the embedding certificate plays the part of the charged stretch if the reading is a point. The designer now holding the enclosure: answer "a superset of two roundings, not of the face".
2. **Is the difference observable?** Name a body, a cell or a reader for which the point and the enclosure give a different verdict, a different refusal, or a different soundness argument. If you can find none beyond a width of one rounding in one reading, say so, say which you would build and why, and say whether this is then a choice for Ev at all or the implementer's with the reason stated at the site.
3. Your position at the end of the round, in one sentence, with confidence. Do not move unless the other's argument is one you cannot answer; a third crossing tells nobody anything. If it is a split, give your side in three sentences for Ev.
Send with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn.

===== DESIGNER A, ROUND-2 REPORT =====

Designer A, round 2 (brief dd4c94b84c), on origin/main 18fa612a7. Nothing built.

## For Ev

**Point 1: I now hold the other report's position. The reading at a cut, and at a joint where a row is no coordinate line, is one point: the entering row's value. The arriving row takes that point as its end. No split remains on this point.** (A *cut* is a joint between two rows on one coordinate line; the *entering* row is the one the loop runs into at the joint, the *arriving* row the one it runs out of.)
- **My round-1 superset argument was wrong.** I said a hull of the two rows' end values holds the face, so it needs no concession, while a point does. But the two values are each a rounding of an evaluation, and the vertex's true chart point need not lie between them. So the hull is a superset of two stored roundings, not of the face.
- Every joint reading therefore rests on the same thing: tier 3's statement that each row is within ε of its carrier and each carrier end within ε of its vertex. That includes the row/column corner's exact meet of two held lines, which is also not the vertex's true point. The hull buys no soundness the point lacks.
- **The meet rule settles it.** At a corner, PR 6975's ratified rule reads neither row's end: a row does not own its ends, and the lift's joints are its ends. A hull at a cut treats the arriving row's own end as a value to keep, which the corner rule already declines. With one rule for every joint, no call anywhere returns a row's own end.
- **What is conceded, and where it is stated.** Near its end, the arriving row is read as running to the entering row's value at the joint, not to its own evaluation there. The gap is a few ulps in the chart and, by inference from tier 3's two checks, within 4ε in metres; no single check decides it.
  - It is stated once, on `Lift::exit_point`, whose doc cites C4.
  - The certificate's list of concessions then cites C4 instead of carrying its own entries for the joint and the vertex.
- **What the lift returns at f64.** One point per joint: `joint_point(i)`, and `exit_point(i) = joint_point(after(i))` wherever row i has a successor. No API carrying both values is needed. That removes my round-1 constraint about the lift's scalar.
- **Checked by reading what these return today at a cut.**
  - `joint_point(i)` is the entering row's own evaluation, and `exit_point(i−1)` is the arriving row's own evaluation, so the lift today holds two readings at a cut.
  - Readers of `exit_point`: `props::quad_lane`, `spline_trim`, `boolean::spline_known`. These are the readers the change moves.
- **A residue no type removes**, as the other report says: a row that is a curve can still be evaluated at its span end. The rule is that a joint is located by the lift's point, never by evaluating a curve at its end.

**Point 2 stays agreed, and is consistent with point 1.** A held value is a stored statement (each row states its line); an end is not. So the run's line is read in the certificate as one enclosure of its members' held values, and the joint's coordinate along the line is the entering row's point. A run breaks at a singular joint (a pole or apex) and where two rows run opposite ways along the line; I take the second from the other report. One consequence for f64 readers: since a run's members may state values a rounding apart, membership of a run is the lift's structure and never a value compare. `props::quad_lane`'s exact-equality split is then a defect of this class.

**Point 3: C4 as ratified already makes this decision, so it is not a new question for you (likely).**
- C4 says "the joint's 3-D coincidence is not decided again in the chart, since it follows from the two rows' envelopes and the edge certificate's pinning". It came in with PR 3919, which you approved ("sounds good!"), and that PR's own content was to retire the ε-level joint comparisons in the chart.
- `on_vertex` is such a comparison: the other report's reading of its two callers shows it compares the joint's two readings at the band. So is the second test in `ends_on_collapse`.
- Removing them applies a ruling you already made. Deciding every joint's gap once at the door would re-add what PR 3919 retired.
- It does remove a refusal the code makes today, so the PR that does it should say so in its body. That is a disclosure, not a question.

## For the orchestrator

- **Points 2 and 4 in your summary: agreed.** On point 4 I take the other's correction: I withdraw `Rim::end_at(v)`. It is keyed on the vertex, so on a seam it names an end and not a sheet. "Which end of this use is here" is a comparison of joints.
- **Point 3:** I disagree that it needs to go to Ev. Provenance as above: PR 3919 (`[ev] C4`), with Ev's own words "sounds good! nice catch on 2". I did not confirm which commit put the exact sentence "not decided again in the chart" into C4, because the checkout is shallow. The PR's stated decision (loop facts as integers, ε-level chart comparisons retired, pole joints as 3-D incidence) carries it either way.
- **What I ran:** reading only. `Lift::joint_point`, `exit_point` and `corner` in `pcurves/lift.rs`; the callers of both; PR 3919's body and Ev's comment, through the API.
- **The probe the other report proposes (print the mirrored disc's three carriers)** decides whether point 2's two held values are faithful to two carriers a rounding apart or come from a faulty derivation. It is worth running before the unit is briefed. Point 2's answer holds either way unless the carriers are one circle as values.
- **Still open, in both reports:** the sphere pose and plane faces (`present_plane` projects carrier ends; the strip's `hi <= 1.0`). Both need joints from the same rule. The other report expects `Along::stops` to become a set of joints; I agree.
