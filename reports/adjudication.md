# PR 9799: correspondence and adjudication (2026-12-23 04:32Z)

Coded as A and B by the recorded byte (179, odd). Reports read in full; the code each names was read at the frozen head.

## Correspondence

| # | the defect | A | B | coding |
|---|---|---|---|---|
| 1 | step 2 takes any boundary meeting on the run for the crossing's, and the run can hold curve that has left the surface's band and come back | F1 MAJOR, demonstrated (red row, a line through the wall, the probes stepping over the dip) | M2 MAJOR, demonstrated (red row, a circle over a plane, crest 12 to 19 zero bands) | BILATERAL, same severity |
| 2 | the fallback for an unread member answers with the first edge found, without the two-places check | F2 MINOR, demonstrated | M1 MAJOR, demonstrated | BILATERAL, severity differs |
| 3 | guarantees of the new code with no row | F4 MINOR, nine green mutants | m6 MINOR and claim 11, nine green mutants (seven shared) | BILATERAL |
| 4 | the `cpair` filing's last sentence is stale | F6 NOTE | claim 12 | BILATERAL |
| 5 | `every_withdrawn_tolerance_stays_withdrawn` is main's red | F5 NOTE | n10 NOTE | BILATERAL |
| 6 | the run's docs argue only one direction | style | S2 | BILATERAL |
| 7 | the `bounds: driver` marker copied from July | style | S7 | BILATERAL |
| 8 | `runs_along` looks unreachable | style, with a green mutant | a green mutant | BILATERAL |
| 9 | after a split at the trim meeting, a spline fragment refuses `Tangency` | F3 MINOR, demonstrated | not raised (claim 5: "not settled") | UNILATERAL A |
| 10 | `speed_range` is no bound for a rational spline at extreme weights | F7 NOTE | "rational spline not run" | UNILATERAL A |
| 11 | `beside_the_trim`'s edge check is a whole escalation wide | style | not raised | UNILATERAL A |
| 12 | two doors for one planar face's boundary | style | not raised | UNILATERAL A |
| 13 | the doc gate is red on a link to the deleted `Reach::bands` | not raised | M3 MAJOR, demonstrated (red gate) | UNILATERAL B |
| 14 | the new refusals reach the user as "a curved face, away from that face's edges" | claim 12 held | m4 MINOR, demonstrated | UNILATERAL B |
| 15 | two moved answers missing from the body | claim 10 names others | m5 MINOR, demonstrated | UNILATERAL B |
| 16 | a search's iterate is stored as the split parameter, zero tangent at a dual | claim 7 held | m7 MINOR, by inspection | UNILATERAL B |
| 17 | a member's kernel fault lost where another member met | not raised | m8 MINOR, by inspection | UNILATERAL B |
| 18 | one edge met, a second in the band's gap, reads the first | not raised | n9 NOTE | UNILATERAL B |
| 19 | one contradiction, two standings (`spline_face`, `trim_side`) | not raised | S1 | UNILATERAL B |

## Tally

None. The one unilateral MAJOR is 13, a broken doc link: a doc-only finding, which item 6(b) leaves out of the tally. It is real and is fixed.

## Accepted

Every finding is accepted, 1 and 2 as MAJOR. On severity:
- **1** is MAJOR. The reading's answer is wrong, and in A's pose it depends on where the probes fall. Neither reviewer found a wrong body.
- **2** is MAJOR: `f64` and `Interval` give different answers to one question, and the one that answers has picked between two equal edges.

**18** stands as the code has it. The crossing is one meeting with the edge the curve comes within the band of; the fragments left by that split are read again, and the second edge is theirs to answer. The code is to say so.

## The re-read of the fixes (2026-12-23 09:09Z)

Verdict APPROVE-WITH-FIXES on `faefbf0f6a7`. Findings 1 and 2 are closed. New:

| # | finding | severity | adjudication |
|---|---|---|---|
| N1 | that `Stays` is a certificate has no row: two mutants green | MINOR, demonstrated, rows supplied | accepted, lands before the merge |
| N2 | an undecided stretch dropped in the fallback loop only: the mutant is green | MINOR, demonstrated | accepted, a row in the same pass |
| N3 | on a surface with no distance, a crossing whose edge meets the trim elsewhere refuses where main read `In` | NOTE, by inspection | accepted: named in the body and filed. It takes a second coincidence, and the refusal is typed |
| N4 | `between`'s speed and curvature are computed and not certified for a rational spline | NOTE, by inspection | accepted: added to the filed row |

The tally does not move: a re-read is the same arm, and none of these is a MAJOR.
