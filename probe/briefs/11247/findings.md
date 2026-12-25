# Review of PR 11247 at a789c9d122: NOT-MERGEABLE-AS-IS

One ordering defect takes certified mass away, and one premise of the table is false. The rest held. Probes and rows are on `review/screened-pair` (eb41c5d2a9b).

## MAJOR

**M1. A kept test is recorded after the pair's own reading, so a leaf that main splits is refused whole.** DEMONSTRATED, sure. (My earlier message; repeated here.)
- `Screen::read` runs the reading, then calls `self.0.rests()`. Main recorded the test first.
- `editor_core::drive::log_read` goes by the first escalation alone. A terminal sliver there refuses the leaf, a refinable one splits it. `classify_replay`'s comment gives this case as the reason for the order.
- Whole union at Sym<Interval>, ε 1e-9: a block slid by v ∈ ±0.08 along a cone-ended rod, its near edge 5.5e-9 outside the wall, the f64 witness clean. Bisected to depth 6: main's order certifies 78% of the box, head 0% (refused at the root, `VertexFaceRead::Curved`, terminal).
- `walk_pairs` goes through the same door (by inspection).
- `a_pair_with_no_answer_leaves_the_turning_gap_open` asks only `contains`, so it cannot see the order. Its own `ClearOverAnOpenOne` case leaves [Normal, Apart].
- Red rows: `a_test_that_stays_stands_ahead_of_the_reading_behind_it` (topo), `a_kept_test_speaks_before_the_pair_it_stands_in_front_of` (sweep probe).

**M2. `Recorded` does not say that the two share a point (claim 2 is false).** Premise DEMONSTRATED, sure. Consequence BY-INSPECTION, likely.
- `vertex_on_curved_face_at` places an end `Out` of this face, then looks it up among all of y's vertices and answers `Placement::Recorded` on a hit. So an edge that ends on the next wall of the same cylinder is "Recorded" against this wall too. `Lies { recorded: true }` with `LyingEnds::Paired` comes from the same lookup.
- I ran the reading on copies behind every pair that the test parts, at f64, over 253 random Booleans. Of 390 parted pairs, 83 came back `Recorded`. All 83 went through that lookup. No parted pair gave `Pierce`, `Lies { recorded: true }`, `Along { recorded: true }` or `Loop`.
- What follows: where a wide box leaves such a gap undecided, head drops it and names the pair `Stands`, and every member has it clear. Nothing is open, so the drive reads an answered `Turn::Pair` and refuses as a flip with no split. Main splits.
- I did not produce that over a box. In two notch scenes built for it, the box either decided the off-face gap or never reached the pair.
- The tracker already has the lookup: `work/cleavetail/sweep-trace-counts-a-face-free-vertex-record-as-the-pairs-event.md`. This PR makes a P4 trace item into something a leaf rests on. The event has to carry the difference before `answers_for_the_pair` can read it.
- Red row: `a_parted_pair_never_reads_as_sharing_a_point`.

## MINOR

**m1. The callers' own conditions are not held by a row.** DEMONSTRATED, sure. These mutants pass all 15 of the PR's topo rows that I ran (`separating::`, `a_pair_read_again_later_is_not_answered`):
- `walk_pairs` always answering, a refusal included
- `examine_pair` always answering, `Deferred` and `Err` included
- `examine_pair` taking an `Err` as an answer
- `rests_undecided` ignoring an unread candidate

The first two also pass 478 and 479 rows of `boolean::{reduce, ops, section_cert}` and `kept_reading` (one red, main's own: n2). I did not run the bell under them; it asks for less on the record, so they should pass it. The table row tests the function, and nothing tests that the caller asks it.

**m2. The body's list of the test's other callers is incomplete.** BY-INSPECTION, sure. Two are missing, and both have the shape this PR fixes: the pair is not shown apart, is read whole behind the test and answered, and the undecided gap stays.
- `replace_face::moved_edges_apart` (`separating::apart`, then `meet_off_joints`)
- the wall check in `draft.rs` (`census::faces_apart`, then `embedded`)

They want a row, or a reason.

## NOTE

- **n1. Off target, main's:** some boxed unions panic with "a held value differs from the one derived again" (`k_stats.rs`, `replay_or_derive`), with the test read either way. Four of 76 random cases, and a grooved cone-ended rod under a second one. `RSP_FROM=1005 hunt` reaches one. DEMONSTRATED, sure. Not looked into.
- **n2. Off target, main's:** `square_search::the_square_wall_arm_agrees_with_the_traced_section` is red at `CAD_FUZZ_SEED=0x58ab72d5d66da3bb`, with no mutant on. The PR does not touch what it reads.

## The claims

1. **What is dropped is owed by nobody:** false through M2. For `None`, and for `Clear` in the walk, parted members agreed every time.
2. **"Shares a point":** false for `Recorded` (M2). No counterexample for the others.
3. **"Clear" is every member's:** held. 307 parted pairs read clear at f64, 91 of them section certificates. None of those 91 was cleared by an event, so `evented` is by reading only: an event's faces are those around the contact's own vertices, so the off-face lookup does not reach it.
4. **What pairs share:** held, by reading and by the PR's rows. A dropped test has its own frame, so a `Kept` reading asked there is left again by the next asker.
5. **`rests_undecided`:** held, by reading. Nested frames splice their escalations and unread names out. `unlogged_but_escalations` drops unread names, as on main; I found no path here that needs one.
6. **`answers_for_the_pair`:** right on `Deferred`, and on `Lies` and `Along` with nothing recorded. Wrong on `Recorded` (M2). I found no other caller that keeps a pair for later.
7. **f64:** held. In 76 random operations only `Apart` rows left the record, and no outcome moved.
8. **Docs:** `Screen`'s "the two items share a point" is false as `Recorded` stands. "What the test left undecided stands beside it" hides the order (M1).
9. **Rows:** m1.

**What the PR buys is real.** On one notch scene, main leaves 19 to 36 `Apart` readings open over boxes of ±1e-3 to ±0.1, and head none.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not exercised: Q6, Q8.

- **S1 (matters most), sure. Q1.** `screen_candidate` holds the body of `rests_undecided` inline: `Frame::here`, the work, `rests_since`, `escalated || unread`. The new function is a second copy one page below it, in the same file.
- **S2, sure. Q1.** "Screen" now names three things: `separating::Screen`, `pieces::Screen` (an unrelated box filter in the same crate), and `k_stats::screen_candidate`, whose "not clear" stands where this one's goes on to be read.
- **S3, likely. Q1.** `Screen` and `census::stand_clear` hold the same gap off the record through `Wanting::reading`, with the order of asking reversed. M1 comes from that: `stand_clear` decides by hand what goes first (`wanting.rests()`, then `relog`), `Screen` does not say. One home would have to.
- **S4, sure. Q3.** `a_pair_read_again_later_is_not_answered` restates the match arm by arm. It leaves out `Pierce`, and it states M2's wrong answer as expected.
- **S5, likely. Q7.** `examine_pair` sorts the event twice within a few lines: `answers_for_the_pair`, then the `recorded` match. They differ only on `None`. `settle_deferred` sorts it a third time. A variant added later has three places to go.
- **S6, likely. Q2.** `Screen::read`'s doc is longer than its body and carries the soundness argument as a duty on `answers`. Nothing enforces it, and the first caller broke it (M2). A named answer (clear, shares a point, neither) in place of a `bool` would make each caller say which it claims.
- **S7, unsure. Q4.** `REDUCE_EDGE_FACES` says that a pair is clear where it leaves nothing the operation builds from. An off-face record is a duplicate of the holding face's, so by that sentence the pair should be clear. Either the sentence or the code has drifted.
- **S8, unsure. Q5.** `rests_undecided` answers `false` with no frame open, so there a screen drops its test unseen. Harmless today.

## What I ran, and what I only read

**Ran:**
- random whole Booleans (turned bodies, arc rods, prisms; union, subtract, intersect), main against head: 76 over a box, of which 47 could be compared. Six certify under both, and four sampled members of each match the witness. No other difference in what the drive would do.
- the 253 f64 Booleans of M2, the chosen scenes, the PR's topo rows, four mutants

"Main" is one binary with a switch that reads the test on the record, not a build of main. The bisecting loop is mine, not `editor_core::drive`. The topo rows ran at opt-level 0.

**Only read:** `editor_core::drive`, the section certificate, `kept_reading`, claims 4 and 5. I did not run the bell row, any `editor-core` test, the gates, or your timings.
