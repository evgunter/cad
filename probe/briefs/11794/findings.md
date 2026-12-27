# Review of PR 11794 at 93dcecb74a

**Verdict: NOT-MERGEABLE-AS-IS.** Asking at the scalar is right, and every f64 case reads the same by reading. But the argument for the third arm is false: a box can keep a cut that its nominal moves, with nothing open. A document that certified on the merge base is then refused at once.

This replaces my early message. The early finding is confirmed on a real build of the merge base, and I now rate it MINOR (m1). M1 below is a different and stronger case.

"Old" is main's doubt: on a build of ff15225b1d for documents, by a toggle in the head's build elsewhere. The two agreed on every document I ran on both.

## MAJOR

**M1. A divider in doubt only through another divider parts with nothing open.** DEMONSTRATED, sure. (`Around::doubts`, `star/place.rs`)

- Document: a unit plate 0.5 thick; a triangular post through it, footprint (0.346, 0) (0.589, 0.31) (w, 0.452), from 0.3 below the plate to 0.5 above; `Intersect` or `Union`. w = 0.3460000027 ± 1.3e-9, eps 1e-9.
- Merge base: 1 leaf, certified 1.0. Head: 1 leaf, refused 1.0, never split. Same for both verbs.
- It refuses as `FlipCrossing` (`EntersRead::Enters`, Negative to Zero), not `Parted`. So the user is told of a change of topology that is none.
- Mechanism, traced: divider d1 is in band of the post's side at reach 0.346 at every member, so it moves. Divider d2 is near nothing but d1, read at the shorter reach 0.3: 0.93e-9 to 2.7e-9, `Open`. At the nominal d2 is in doubt and moves. Over the box it stays, and d1 is no longer there to be read against it, so no reader asks and no escalation exists.
- A smaller box would do: `[4e-9, 9e-9]` of the turn certifies on the head. Nothing asks for the split.
- Not a lone pose: a random hunt (about 550 poses, post corner on a plate's edge) gave 2 that go from certified to parted with nothing open, and 1 the other way.
- What is false: "whoever reads that side finds it open too and has the box split" (`doubts` doc), the same sentence in F100, in the closed row and in the PR's table. It fails for any reading in `doubts` that no reader makes. A line against another divider is one.

## MINOR

**m1. Wide boxes about an in-band nominal lose their certificate.** DEMONSTRATED, sure of the numbers; severity likely.
- Post standing on the plate, footprint (0.4, 0) (0.7, 0.35) (0.6, 0.6) (w, 0.5), union, 32 leaves. w = 0.400000003 ± 1e-4: base 1.0 in one leaf; head 0.50 certified, 0.4999 FlipCrossing, leaf budget spent. ± 1e-8: 1.0 against 0.874.
- M1's document at ± 1e-6: 1.0 against 0.011.
- MINOR because the base's certificate was luck: the box is centred on the nominal, so its middle was in band. Off centre (turn in [-1e-6, 1.2e-6]) the old doubt refuses too. The new answer follows E6. The body should still say it: "no leaf was seen" does not cover it, and a nominal typed to 8 or 9 digits lands there.

**m2. The box moves a cut that no member moves** (claim 4). DEMONSTRATED in a unit probe only; no document. Sure.
- Two faces bent alike by one parameter k in [0.9, 1.1], slope 0.5 eps, an edge of reach 5. All four members sampled: no doubt. Box: in doubt.
- `bend.point_value() == Some(0.0)` is true at a member, where k - k is 0, and false over the box, whose bend is a wide enclosure of zero. The box goes on to the bent reading at `far` and finds it in band. New with this PR: the old doubt says false there.
- So "none the other way" holds of what was counted, not of the rule.

**m3. The P2 row's "no pose is known" is wrong; one is easy to find** (claim 5). DEMONSTRATED at topo level, sure. Pre-existing.
- `hunt dartthrough/shear/rsub 3e-9 1e-10 0`: the same three cuts are in doubt in both runs, and `Enters` differs, Positive against Negative, with nothing open. It parts alike under the old doubt.
- The box must be nearly all in band, so a few eps wide. No wrong body seen. P2 stands; the row should carry the pose, and say that it can refuse as `FlipCrossing`.

**m4. No row catches the flat test dropped** (claim 9). DEMONSTRATED, sure. All 12 of `place.rs`'s rows pass at the three eps without `bend.point_value() == Some(0.0)`. It is also the line behind m2.

## NOTE

- **n1 (claim 9).** The other mutants are caught at 1e-9, 1e-6 and 1.4e-12: `Open` as in band, in band as `Open`, near and far swapped, the middles. At 1.4e-12 `a_divider_that_turns_with_its_face...` does not catch the middles, as the body says; the three-case row does, so its run there adds nothing. Its doc ("over some width they stand in band") is untrue there.
- **n2 (claim 2).** BY-INSPECTION, likely. `Indeterminate::in_band`'s own doc says that it "says nothing of the box's members" and names `terminal_sliver` for that. On this path the margins are plain, so I found no way to an `open` one and the answer is right today. The code asks the other question from the one its doc states.
- **n3 (claim 2).** `any` over readings: where offset A is in band for some members and B for the rest, every member moves and the box does not. By reading; M1 is the realised form.
- **n4 (claim 1).** BY-INSPECTION, sure for finite values. The four arms equal the old expression at both edges, for negative offsets and infinities, bend zero or not. NaN differs: old "in doubt", new "not". I know no way to reach it. I did not learn how many of the 41,111 dividers were bent or at the band's edges; the body should say.
- **n5 (claim 6).** BY-INSPECTION, unsure. The retry memos have a per-node cap (`SymRetry::max_forms`), and the doubt's asks fill the same memos. So an unlogged ask can in principle leave a later decision numeric: undecided, never wrong. I looked for no case.
- **n6 (claim 7).** BY-INSPECTION, likely: all four callers project with `without_tangent`, and `cut_again` and `divided` read middles as before. No dual was run.
- **n7 (claim 8).** Fine. At opt-level 1, a doubt beside 48 edges and 49 planes: mean 0.28 ms against 0.15; beside 4 and 5, 0.029 against 0.017. The document at w = 0.41 ± 1e-4: 0.30 s against 0.29. This is a synthetic set of directions, not a real vertex.
- **n8.** The closed row says that the bisector lies in the plane of "another face" of the second prism. Unsure: in a star of a pierced edge I traced, the exact tie was with the divider's own wall.

## Style

Exercised: Q1, Q2, Q3, Q4, Q7. Read lightly: Q5, Q6, Q8.

- **Q2, matters most, sure.** `doubts`' third paragraph argues at length for an invariant that nothing enforces, and it is false (M1). It stands in four places: that doc, F100, the closed row, the body.
- **Q1, likely.** `Off::{InBand, Open}` is `ladder::Undecided::{InBand, Aborts}` again, whose `of` calls itself "the one classifier of an undecided reading". `Off` adds the two decided arms.
- **Q7, likely.** `Beside::reach: Option` has three readers with three meanings for `None`: `within` takes the other's reach, `lies_along` infinity, `near`/`far` skip it. Only a plane from `Around::plane` is `None`, so the `None` is a kind of thing, not a missing length.
- **Q7, unsure.** `unlogged` around asks that are already `check_unlogged` is there only for `in_attempt`. The comment says so, but two doors for one silence is easy to undo by mistake.
- **Q7, likely.** `doubts` reads own-star faces and edges, partners and dividers as one set, though only some have a reader. That mix is what lets M1 through.
- **Q3, sure.** See m4 and n1.
- **Q4, likely.** I searched `topo` and `docs` for "value channel" beside dividers and found no other text that rests on the old module sentence.

## What I ran

- Documents through `editor_core::drive`: 14 on the merge base, the same 14 and 4 more on the head under both doubts.
- 800 fixed cases of pose, verb and box at topo level, and about 550 random ones, each under both doubts.
- `place.rs`'s 12 rows and 2 probes, under 6 readings at 3 eps, called from the library.

**Not run:** topo's own unit-test binary (the container restarted during its build, so I ran the rows without it), clippy, the gates, any hosted suite, and the two rows the PR turns green. The body's counts were not repeated.

Probes: `review/a-cut-in-doubt` at 5d574afc7e, `probe/11794/README.md`.

# Decisions of the orchestrator (2026-12-27)

**The doubt goes.** M1 shows that no choice of arms saves it: whether a divider moves is decided by a reading that no reader
makes again, so a box and its member can choose apart with nothing open. "A divided corner is always cut anew, in its widest
gap" replaces it, if the suites hold (as asked at 04:18Z).

- **M1 TAKEN, as the test of the new rule.** These go into the rows, whole record, box against member:
  - M1's document at ± 1.3e-9 and at ± 1e-6, `Intersect` and `Union`;
  - m1's document at ± 1e-4 and ± 1e-8;
  - m3's pose (`hunt dartthrough/shear/rsub 3e-9 1e-10 0`).
  And run the reviewer's hunts under the new rule (800 fixed cases, and as many random ones as the 550): how many part with
  nothing open, and how many certified on the base and do not now. The number for the last must be 0, or each is named.
- **The new rule has a switch of its own**, the tie of two widest gaps. M1's lesson applies to it: a verdict that no reader
  makes again picks a construction. So say what a box does there: whether the gaps' widths over the box can order otherwise
  than at a member, and what then differs on the record. Draw poses at the tie, as the hunt draws them at the band. If a
  document of the base is lost there, tell me before you write further.
- **m1 TAKEN**: the body says that the base's 1.0 at a centred nominal was luck, and what the new rule gives.
- **m2, m4, n1 to n5, and the style findings on `doubts`, `Off` and `Beside::reach`** go with the code that they are about.
  Whatever of it survives in the new rule is swept for the same.
- **m3 TAKEN**: the P2 row carries the pose if it still parts, and says that it can refuse as `FlipCrossing`. If the new rule
  cures it, the row closes on that run.
- **n6**: the new rule's reading of a dual is said at the code, one line, or shown by a row.
- **n7**: time the new cut on the same set (48 edges and 49 planes; 4 and 5).
- **n8 TAKEN**: the closed row says which plane the tie was with, from the trace.
- **Mine, from before**: the far-stated half comes out of the new GREEN row; the slab row is named; `which-conic-is-read-across-…`
  closes on its six frames; the lofted square is the lofts lane's figure.

**After the fix pass**: the mechanism is new, so the same reviewer reads the new cut and runs its hunts on the new head
(not the whole unit again).
