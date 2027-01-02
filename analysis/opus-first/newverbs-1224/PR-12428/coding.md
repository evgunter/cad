# Blind coding of reviews A and B, unit 17bc5d88db5

Sources: the two reports, rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`, and the code at the frozen commit, read with `git show`. I built nothing and ran no test of the unit. For the cut heights (section 4, items 3 and 4) I redid the arithmetic in a small script of my own.

Verdicts: A NOT-MERGEABLE-AS-IS, B APPROVE-WITH-FIXES.

"Style", "in claim" and "deviation" mean that the reviewer raised it only there, with no severity. "Run" means a probe, a red test, a surviving mutant or a measured value by that reviewer. "Read" means by inspection.

## 1. Every distinct finding

| # | Finding | A | B | Coding | Class | Demonstrated |
|---|---|---|---|---|---|---|
| 1 | The nominal shank joins only as `union(thread, shank)`. The other order refuses as a kernel defect, and nothing discloses or tests it. A adds that a thread of 2 to 4 starts refuses in both orders | M1 MAJOR | M1 MAJOR | BILATERAL | code | Run, both |
| 2 | `Stood::round` asks for an exact zero in computed numbers, so a side parallel to a turned axis can stay a fit. A adds that turning the axis by π in a document loses 44 of a spring's 67 names, that the unit's own names test is red on it, and that the names README is false there | M2 MAJOR (and M3, first bullet) | m3 MINOR | BILATERAL, severity differs | code | Run, both (the names loss: A only) |
| 3 | `helix_edge` calls `Body::face_surface` inside `topo`, so the gate `the_public_surface_door_is_read_only_outside_the_crate` is red. The PR says that the gates pass | M3 MAJOR, third bullet | not raised | UNILATERAL A | code | Run, A |
| 4 | `a_square_wire_spring_keeps_a_face_to_its_axis` still expects two places and is red, because the new cuts add two | M3 MAJOR, second bullet | not raised | UNILATERAL A | code (a test not updated) | Run, A |
| 5 | No test sees the volume's pad or its charge to the ribbon | m1 MINOR | m5 MINOR | BILATERAL | test-gap | Run, both (surviving mutants) |
| 6 | The vertex refusal reads the face's plane and not the face, so a face clear of the thread is refused | m2 MINOR | m1 MINOR | BILATERAL | code | Run, both |
| 7 | At 1e-6 no nominal bolt joins, against the row's "three tolerances", and the PR body does not say so | m3 MINOR | m2 MINOR | BILATERAL | doc or claim | Run, both |
| 8 | No bolt test writes the STEP file that the row asks for | m4 MINOR | m2 MINOR | BILATERAL | test-gap | Read, both |
| 9 | No test puts a plane closer to a vertex than one tolerance, so the near end of the band can be moved to 0.9 of one | m5 MINOR | not raised | UNILATERAL A | test-gap | Run, A (surviving mutant) |
| 10 | A saved name of the whole edge beside a crest now names nothing. B adds that no pieces are offered, that the PR is silent, and that no test resolves an old name | in claim 9 | m4 MINOR | BILATERAL | contract or API | Read, both |
| 11 | The PR body says that a piece is named "by its turn and half"; it is named by one ordinal | not raised | m4 MINOR | UNILATERAL B | doc or claim | Read, B |
| 12 | A foot on a face's own boundary can be read as off the face and the suites that B ran stay green | not raised | m5 MINOR | UNILATERAL B | test-gap | Run, B (surviving mutant) |
| 13 | The length bound without the controls before the first span survives the crest and sections suites. B says that a `topo` row may kill it; A reports that row killing "one control short" | not raised (A's kill answers it) | in claim 11 | UNILATERAL B | test-gap, apparently none | Run, B |
| 14 | The averages beside `FIRST_CUT` do not match the PR's table, and a better place exists | n1 NOTE | not raised | UNILATERAL A | doc or claim | Measured, A; doubtful, see section 4 |
| 15 | The scan that fixes `FIRST_CUT` is retaken by nothing | S10 style, n1 | S6 style | BILATERAL | doc or claim | Read, both |
| 16 | `carrier_metric_length` is no bound past the ends of the knots, nor was main's | n2 NOTE | n1 NOTE | BILATERAL | code | Run, B |
| 17 | Other `topo` tests are red or flaky and have rows as red on main | n3 NOTE | not raised | UNILATERAL A | code, not the unit's | Run, A (not run on main) |
| 18 | The comment's "0.27 of a tolerance at the most of these" does not hold: 0.55 and 9.3 measured | not raised | n2 NOTE | UNILATERAL B | doc or claim | Run, B |
| 19 | The loss table's `k/n` column is up to 1.3 points off | not raised | n3 NOTE | UNILATERAL B | doc or claim | Measured, B; my count agrees |
| 20 | Main's volume bracket of a bare thread misses the ideal volume | not raised | n4 NOTE | UNILATERAL B | code, not the unit's | Run, B |
| 21 | The loosened width limit is many times what is needed | in claim 8 | in claim 8 | BILATERAL | test-gap | Measured, both |
| 22 | A stated helix edge will undo the cuts, the vertex refusal and the `SubArc` names, which breaks saved names a second time | in claim 12 | in claim 12 | BILATERAL | contract or API | Read, both |
| 23 | The in-band reading by the foot serves planes and cylinders only | S1 style | S1 style | BILATERAL | code | Read, both |
| 24 | `ScrewNet::helix` writes the certificate's stray out a second time | S2 style | S2 style | BILATERAL | code | Read, both |
| 25 | `a_longer_screw_is_decided_by_no_more_questions` allows eleven times as many | S3 style | S12 style | BILATERAL | test-gap | Read, both |
| 26 | "As close as a short one's" allows six times worse | S3 style | S13 style | BILATERAL | test-gap | Read, both |
| 27 | The wall counts became 2 and no count of crest and root faces replaced them | S4 style | S7 style | BILATERAL | test-gap | Read, both |
| 28 | The first cut's number is written in many places | S5 style | S5 style | BILATERAL | code | Read, both |
| 29 | `ByHalfTurns` says that the last piece is a quarter to three quarters of a turn, which is false for one piece | S6 style | S11 style | BILATERAL | doc or claim | Read, both |
| 30 | NaN stands for "not computed" in `PieceHull` | S7 style | S17 style | BILATERAL | code | Read, both |
| 31 | The sector of a piece that was not met is filled with its neighbour's (`projected.rs:2946`) | S7 style | not raised | UNILATERAL A | code | Read, A |
| 32 | Arguments paired into tuples | S8 style | S21 style | BILATERAL | code | Read, both |
| 33 | `round` drops its refusals through `.ok()?` | S9 style | S9 style | BILATERAL | code | Read, both |
| 34 | A thread's vertex is any vertex of two edges beside a screw face, one of three recognisers, and the lever's text states the sweep's choice | not raised | S3 style | UNILATERAL B | code | Read, B |
| 35 | At 1 to 10 tolerances both outcomes pass, and no test takes the lever's advice | not raised | S4 style | UNILATERAL B | test-gap | Read, B |
| 36 | `half_turns` takes 0 for a pitch with no ends and then would not stop | not raised | S8 style | UNILATERAL B | code | Read, B |
| 37 | Two invariants are held by a comment only | not raised | S10 style | UNILATERAL B | code | Read, B |
| 38 | The doc says that a point on the crest is on the boundary; the test asserts only that it is no error | not raised | S14 style | UNILATERAL B | test-gap | Read, B |
| 39 | A rebuilt `Band`'s smaller number is printed to the user as "that band" | not raised | S15 style | UNILATERAL B | contract or API | Read, B |
| 40 | A cylinder's wall is still fitted and certified, then dropped | not raised | S16 style | UNILATERAL B | code | Read, B |
| 41 | The README and `screw.rs` still say that every wall is fitted and keeps its screw | not raised | S18 style | UNILATERAL B | doc or claim | Read, B |
| 42 | A half turn is spoken as "sub-arc N of" | not raised | S19 style | UNILATERAL B | contract or API | Read, B |
| 43 | Three new rows are linked from no page | not raised | S20 style | UNILATERAL B | doc or claim | Read, B |
| 44 | A `panic!` arm exists for exhaustiveness only | not raised | S22 style | UNILATERAL B | code | Read, B |
| 45 | "At 20 turns the default volume of a document and of Python is met" has no test | not raised | deviation | UNILATERAL B | test-gap | Read, B |
| 46 | No row schedules two sides in one line, and `[sweep.screw]` has no *Not yet* for it | not raised | deviation | UNILATERAL B | doc or claim | Read, B |
| 47 | The finethread row still says that its four tests are pinned red | not raised | deviation | UNILATERAL B | doc or claim | Read, B; the text is there |
| 48 | The merge's second parent is not the commit that the PR names (B: harmless) | not raised | deviation | UNILATERAL B | doc or claim | Read, B |
| 49 | When turns are added, the shorter thread's last piece keeps its name and changes its extent | not raised | in claim 9 | UNILATERAL B | contract or API | Read, B |

## 2. Each MAJOR

- **A M1** (operand order): B raised it, as MAJOR. B did not try a thread of several starts.
- **A M2** (turned axis): B raised the same cause, the exact test in `Stood::round`, as MINOR. B did not see that an axis edit loses names or that a test is red on it. B's claim 9 says that names held.
- **A M3** (three red tests) covers three things. The first is a symptom of M2. B did not raise the other two (findings 3 and 4) at any severity, and says that it did not run the other crates' suites or `topo`'s and `editor-core`'s own tests.
- **B M1** (operand order): A raised it, as MAJOR.

## 3. Tally candidates under rule 6

**Candidate 1: finding 3, the `topo` gate.**
- (a) Unilateral and MAJOR: yes, as part of A's M3.
- (b) Class: code. Yes.
- (c) Dedup: its own cause, shared with no other finding. Yes.
- (d) By execution: yes, a red test. The code agrees: `helix_edge` has `.face_surface(` in `quad_lane.rs`, and the gate allows only `body.rs`.
- (e) Fair pair: neither report says that the review was interrupted or truncated, and both name one head. I did not see the briefs, so the orchestrator has to confirm that the methods were the same.

**Candidate 2: finding 4, the spring test not updated.**
- (a) Yes, as part of A's M3.
- (b) Yes if a stale red test counts as code. It is not a doc or claim finding. This is the weakest condition.
- (c) Its own cause: the new vertices at 902 and 1902, and not the rounding of finding 2. Yes.
- (d) Yes, red at three tolerances. The code agrees: the test asserts two places, and the cuts stand at 0.451 and 0.951 of a turn of a 2 mm climb.
- (e) As for candidate 1.

If the tally counts findings as a reviewer headed them, these two are one entry (A M3).

**Not a candidate: finding 2.** It fails (a), since B raised the cause as MINOR. If the adjudicator holds that the loss of names on an axis edit is a separate defect, it would pass (a), (b), (c) and (d).

No MAJOR of B's is unilateral.

## 4. Contradictions on a fact

1. **Without the pad, does the bracket still hold?** A: 6 of 18 brackets at 1e-9 no longer hold the screw's own volume. B: with the pad and the ribbon's charge both removed, every bracket still held, four times narrower. B removed more, so its brackets should fail sooner. Sizes and turns differ. The code does not settle it; both probes have to be compared.
2. **Several starts.** A built threads of 2, 3 and 4 starts. B says that the sweep has no starts parameter, so there is nothing to try. There is indeed no such parameter, but an outline with several crests in one climb draws such a thread, so B's conclusion does not follow.
3. **The loss table.** A says that it reproduced the table to its rounding. B says that the two rows of steps reproduce and `k/n` is up to 1.3 points off. My count gives B's twelve `k/n` numbers exactly; the table has 7 where the count is 8.3, and 5 where it is 6.1. B is right.
4. **The scan's comment** (A only, against the unit). A's averages, 3.2, 3.9 and 8.1, are right for the table's 12 pitches. Over 17 ISO pitches from 0.25 to 3 mm I get 2.3 and 2.7, the comment's numbers, and 8.3 to 8.6 for `k/n`. So the comment and the table seem to average different pitches and need not disagree. A's better place (0.498 of a half turn) gives A's numbers on 12 pitches, but 5.0, 4.3 and 5.8 on the 17, which is not better. The list of 17 is my guess.
5. **Where the refusal at 1e-6 is disclosed.** A: in the finethread row and a test's comment. B: in a test helper only. The row `a-thread-is-seldom-cut-at-a-loose-tolerance.md` says that such a shank is not joined at 1e-7 or looser. A is right.
6. **What the growth test asserts.** B says that it checks only a subset. The code also asserts how many names are added and that each is a `SubArc` or `SubArcJoint` of 6 or more. B is wrong there.
7. **The document's diameter test.** B says that no one has run it. A ran it, and it passes at three tolerances. B could not have known.
8. **Claims 9 and 10.** B says held, A says broken. This is scope and not fact: B read the names code and ran only the four screw suites, where both found no red. A also ran `topo` and `editor-core`.

Two that look like contradictions and are not. An axis at 45° gave cylinders for A, and a cylinder crest with a fitted root for B: the result depends on how the written numbers round. A's surviving mutant of the band's near end (0.9 of a tolerance) and B's killed one (a whole tolerance) are different mutants, and the test steps from 0 to 1.

## 5. Counts

Distinct findings: 49. Bilateral: 21. Unilateral: 28.

| | A only | B only |
|---|---|---|
| MAJOR | 2 (one heading, M3) | 0 |
| MINOR | 1 | 2 |
| NOTE | 2 | 3 |
| Style | 1 | 11 |
| In a claim or deviation | 0 | 6 |
| Total | 6 | 22 |

Bilateral with any MAJOR: 2. Number 1 is MAJOR on both sides; number 2 is MAJOR for A and MINOR for B. Number 10 is MINOR for B and only in a claim for A.

## 6. What I was unsure of

- Whether finding 2 is one defect. I coded it by cause. Its worst effect, the lost names, is A's alone.
- Whether A's M3 is one tally entry or two, and whether a stale test is in class (b).
- Whether the multi-start refusal is a defect of its own. I kept it in finding 1, since A gives the same likely cause, by inspection.
- Finding 10: A states it in a claim without calling it a fault.
- Findings 13, 17, 20 and 48 may not deserve a number: one seems answered by A's run, two are not the unit's, and one is called harmless. Without them there are 45 findings and 24 unilateral.
- I did not see the PR body, so what either reviewer says of it is unchecked. I did not check every style item against the code.
- Rule 6(e) needs the briefs, which I was not given. Several runs of both were cut by time limits that the reviewers set themselves, and I did not read that as truncation.
