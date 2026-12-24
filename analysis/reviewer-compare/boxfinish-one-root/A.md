# Review of PR 10287 at da6a1fa8d — verdict: APPROVE-WITH-FIXES

No `Ok` with a crossing unsaid turned up. One regression (a decided pair now refused) is demonstrated, and five mutants of the new code are green against the PR's rows. Rows: the review's own branch `crates/geom-brep/src/curve_pair/one_root_review_rows.rs` (branch = main + frozen head + that file).

## Findings

**MAJOR**: none.

**MINOR 1 — the "in the zero" question on a reflection past an end refuses decided pairs, and is a regression from the merge-base.** demonstrated, sure. `pose.rs:1894`.
- Row `a_leaning_lines_reflection_past_its_end_is_one_meeting` (ignored on the branch): the PR's own `a_reflection_past_a_lines_end_is_not_owed` pose with the reflection 1.5 ε over the plane instead of 0.4 ε. The line stops 22 nm past its crossing; the reflection is ~100 µm past that end, so the near miss is off the line and the spans hold one meeting. **Red at head** (`PairWalkRead::PairGap`, both orders), **green at merge-base 34991f6a9**, **green under the body's green mutant**.
- Differential over 59,000 draws, both orders: that mutant turns 78 reads from refusal to answer and the distance oracle flags none of them. Against the merge-base, 37 leaning reads went answer → refuse.
- So for claim 4's last question: I could not write a row that needs the question, and the row that tells the two apart shows the question is what refuses. Sketch of why it may be unneeded (by inspection, unsure): along the stretch from what the spans hold to the reflection, the distance is at most the reflection's own, so the end that cuts it off is within that distance and is found or held where that is ≤ the escalation. I have no proof for a reflection past the escalation.
- The body calls this kind "its near miss is left open"; here the near miss is not on the spans. It has no tracker row (also Style S7).

**MINOR 2 — mutants green against `found_meeting_rows` (30 rows) and what kills them.** demonstrated, sure.
| mutant | PR's rows | row on the branch |
|---|---|---|
| line's touch asked at the trough alone (drop `touch(range.at_hi)`, `pose.rs:1881`) | green | `a_line_touching_at_the_residuals_crest_leaves_nothing_owed` |
| reflection past an end asked of the line's end alone (drop `past(b, mirror)`, `pose.rs:1894`) | green | `a_reflection_past_an_arcs_end_is_not_owed` |
| circles' touch without the slant (`pose.rs:2514`) | green | `two_circles_touch_counts_the_height_of_one_over_the_other` |
| touch without `flat` (`pose.rs:1882`) | green | none: differential 60 reads refuse → answer, none flagged. Either the gate is not needed or no row says why it is |
| `owed` compares the first with the first of the rest only (`pose.rs:3085`) | green | none: I could not make it observable; the extra offer rings or joins |
Each branch row is red for its mutant alone and green at head (measured). The body's mutants reproduce; "two found leave none owed" reddens five rows here, not four.

**NOTE 1 (claim 1), measured.** At head: my line×conic draws 24,000 (sizes 3e-8 to 1e3, ellipses to 50:1, lean, ends near roots/extremes/both, arcs that nearly close), circle pairs 23,000 (inner and outer near-touch, near-equal radii, slant), the arc-gap harness 12,000 at seeds 1 and 7; both orders. Zero confirmed misses. Eight flags of the harness's sampling oracle all cleared under a Lipschitz march I added. Same draws at the merge-base: 403 reads flagged.

**NOTE 2 (claim 2), by inspection, likely.** The side is the right question for a flat pair: an end within ε of the other span lies in its root's zero stretch unless the extreme between is within the zero, which the touch takes first. First-alone is enough at `f64`; where the first's sine is exactly zero the cost is an extra offer. Two found on opposite sides with the extreme in the gap go to `stretches`, unchanged.

**NOTE 3 (claim 3), measured + by inspection.** Circles one inside the other and near-equal radii are in the 23,000 draws. The one-arc claim holds for circles exactly (the distance is monotone between the extremes) and the slant is counted.

**NOTE 4 (claim 4), by inspection.** "At most two stretches" holds (degree two, at most two minima). The walk to the cutting end holds. The "ripple" step (`pose.rs:658-663`) I could not verify as written: unsure. At `f64` a found end on the reflection's side makes `owed` answer `Neither`, so the branch fires only where the spans hold nothing of that stretch or the cutting end is held.

**NOTE 5 (claim 5), by inspection + measured.** Every open question offers (`first_road` answers only on a decided verdict). 1,200 boxes of the harness: one box/member disagreement (draw 41, a sub-ε arc), identical at the merge-base, with open records. `RootSide` is never open on an answered box there. `owed`'s compare is logged outside `first_road` (`pose.rs:3083`), so an open side can stay on the log of a read that then answers: unsure whether meant.

**NOTE 6 (claim 6), measured.** Answer → refuse against the merge-base in my draws: 183 reads. 146 are flat, all on `CarrierRead::Gap` (the extreme between the roots read in the gap: undecided by C5, taken from the predicate, margins not checked one by one). 37 lean (MINOR 1). Refuse → answer: 2,485 reads, none flagged. No everyday pose found: an arc closed by its chord has an end at each root and reads `Neither`; the leaning refusals need a joint about 1e-4 off tangent that also leans.

**NOTE 7 (claim 7), measured in part.** At `meet`: a 3 µm arc of radius 0.3 (and a 0.3 µm one) wholly in the zero of the r = 0.1 circle refuses on `MeetRead::Stretch` with its two ends found, in both orders, at head and at the merge-base, as the filed row says. Where the other rim is itself cut at the touch, all sixteen pairs answer. The union-level claims (which order stops where, and that the filed row cures it) I did not run: inferred.

**NOTE 8 (claim 8), measured.** Two conics in one plane 12,000, lines leaning 1e-9 to 3 rad 12,000, near-coaxial circles 12,000: zero flags.

**NOTE 9.** Three reads in my draws report a meeting point more than 1.05 ε off a span in one order; same three at the merge-base. Not looked into.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only within `pose.rs` and `found_meeting_rows.rs`. The three that matter most are S1, S6, S7.

- **S1 (Q1, `[one-way]`), sure.** `in_zero` (`pose.rs:1961`) and `Slant::within_zero` (`pose.rs:2030`) prove the same `TouchZero` margin; one detaches its record and the other always logs. Two readings of one fact in one function's reach.
- **S2 (Q1), sure.** `one_stretch` names two things inside `line_conic`: the free function (`pose.rs:1981`, called at 1796) and a closure (`pose.rs:1880`).
- **S3 (Q1/Q6), likely.** The body says `found_run` is now inside the touch's reading and "left as it was" (`pose.rs:1878`): a second version that did not replace the first, with no row.
- **S4 (Q4), sure.** `Range::extremes`' doc (`pose.rs:2896-2898`) still says a distance's extreme in the gap "escalates ([`owed`])"; `owed` no longer reads extremes, `all_roots` does.
- **S5 (Q2), likely.** Thirteen lines of module docs (`pose.rs:652-664`) defend one condition (`pose.rs:1894`), by an argument nothing checks, and the condition's mutant is green.
- **S6 (Q3), sure.** `a_reflection_past_a_lines_end_is_not_owed` (`found_meeting_rows.rs:942`) leans the line so the reflection stays 0.4 ε over the plane: the premise leaves out the case that refuses. The class: each new row tries one orientation (one extreme, one span's end, flat circles); look at the other for each.
- **S7 (Q6), sure.** "28 leaning lines… no tracker row" and "the other 6… I did not work out their bulge" are disclosed and unscheduled; the 78/34,000 and 0-missing figures have nothing that takes them again.
- **S8 (Q7), unsure.** `line_conic` matches `Owed::Other` twice, the first under a guard (`reflected`) that writes to the log, with an early `return` inside the arm (`pose.rs:1891-1902`). I would not have nested it so.
- **S9 (Q1), likely.** The touch is spelt twice (`level.gap(at)` at `pose.rs:1879`; `(extreme² + slant²).sqrt()` at `pose.rs:2514`) and "found something and a touch" is asked in each caller rather than where `owed` is.
- **S10 (Q5), unsure.** `owed`'s doc says an open side's root "is offered" (`pose.rs:3067-3071`); only the first meeting's reflection ever is. `Owed::Neither` says "each root has a meeting that accounts for it" where the code asks one pair.
- **S11 (Q3), unsure.** `a_root_of_an_open_side_is_offered_over_a_box` (`found_meeting_rows.rs:882`) collects each read's escalations through `both` and discards them.
- **S12 (Q3), unsure.** `review3_a_meeting_off_the_carrier_says_so` keeps its assertion by swapping the operands (`a_closed_conic_in_the_partners_face.rs:2510`); it holds only while that order refuses. Disclosed, and the claim is also held in `carrier_cross`.
- **S13 (Q8), unsure.** The closed row is dated `closed: 2026-12-23` beside a sibling opened 2026-12-24.

## What I ran
- measured: the diff and all draws above from a scratch crate against the frozen head, the merge-base `pose.rs`, and two mutants (differentials); 16 mutants against `found_meeting_rows`; the branch rows at head, at the merge-base and under five mutants; `curve_pair::` lib rows once at head (364 passed); `work.py lint` (ok).
- read: `pose.rs` module docs "The spans' ends" through "A found meeting that is all of them" and the changed functions, `curve_pair.rs` `meet`/`closed`, README "Two curves", the three DESIGN clauses, the PR body (no comments), both tracker rows, the `sweep` and `topo` diffs.
- not run: `sweep`, `topo`, any union, `Interval` draws of my own, the other ε's.

## Ratings
- Idiom and structure: 3. `owed` as an enum is clean; around it are two spellings of the touch, a shadowed name and a kept-but-subsumed reading.
- Test quality: 4 for the defect (every body mutant but the disclosed one is red), 3 overall: five mutants of the new shortcuts are green and one row's premise hides a regression.
- Honesty of docs and comments: 4. The body discloses the green mutant and the new refusals; it under-reads the leaning kind as open where it is decided, and one doc link went stale.
