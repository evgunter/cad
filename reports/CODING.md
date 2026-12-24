# Coding of A.md and B.md

Judged from the two texts alone. "A4" is A's finding 4; "style Q3" is a style-list item under that question. A style or claims item carries no severity in either report, so it is written "ungraded". Where one finding carries several rows, each row takes that finding's severity.

## 1. The correspondence

| # | Defect or remark | A | B | Raised by | Class |
|---|---|---|---|---|---|
| 1 | `side_at`: a certificate that runs out during the cross-check is dropped, so the cap chooses between a side and `Crosses` | A1 MINOR, DEMONSTRATED; also style Q2 | B8 NOTE, BY-INSPECTION | BILATERAL | code |
| 2 | The search misses points that are well clear, so "no miss is known" is false | A2 MINOR, DEMONSTRATED | B2 MINOR, DEMONSTRATED; also style Q5 | BILATERAL | code |
| 3 | A loop that crosses itself reads a side: `beside` looks at few places, the search stops at the first side, and the docs overstate what is seen | A3 MINOR, DEMONSTRATED; also style Q5 | B4 MINOR, DEMONSTRATED; also style Q7 (first level) | BILATERAL | code |
| 4 | The certificate's 2ε charge on the plain distance (`stands_clear`, `closing_off`) is held by no row, because the search's filter masks it | A4 MINOR, DEMONSTRATED | B1 MINOR, DEMONSTRATED; also style Q3, Q5 | BILATERAL | test-gap |
| 5 | `spot`'s `creased` guard is held by no row | A4 MINOR, DEMONSTRATED | B6 NOTE, DEMONSTRATED | BILATERAL | test-gap |
| 6 | The seam tie in `winds_round` is held by no row | A4 MINOR, DEMONSTRATED | B6 NOTE, DEMONSTRATED | BILATERAL | test-gap |
| 7 | `RanOut` is required by no row; reporting it as `Thin` stays green | A4 MINOR, DEMONSTRATED | B3 MINOR, DEMONSTRATED | BILATERAL | test-gap |
| 8 | `Thin` also stands for "the search did not find a point" | style Q7, ungraded, BY-INSPECTION | B3 MINOR, DEMONSTRATED; also style Q5 (`Thin`'s doc) | BILATERAL | contract-API |
| 9 | `loops.rs:125` drops the cause of an unread side | A7 NOTE, BY-INSPECTION (no label given) | B3 MINOR, BY-INSPECTION for this part | BILATERAL | code |
| 10 | The proof takes every point to be within ε of the sheet; a vertex is not held to that | A5 NOTE, BY-INSPECTION | B9 NOTE, BY-INSPECTION | BILATERAL | doc-or-claim |
| 11 | The rounding-charge row rests on a stored-extent bound that is not asked of splines, so its `admitted` guard names the wrong bound | claims, "two late edits", ungraded, BY-INSPECTION | B5 MINOR, BY-INSPECTION | BILATERAL | doc-or-claim |
| 12 | Two searches for one question: `clear_point` and the one in `turn.rs` | style Q1, ungraded | style Q1, ungraded | BILATERAL | code |
| 13 | The 2ε "clear" rule is spelled separately in the search and in the certificate | style Q3, ungraded | style Q1/Q2, ungraded | BILATERAL | code |
| 14 | The author's mutants and face count were not taken again after the last edits | style Q6, ungraded | deviations, ungraded | BILATERAL | process |
| 15 | The hosted gate is green with its jobs skipped, and the results are owed | A6 NOTE, no label given (read from the CI state) | none | UNILATERAL (A) | process |
| 16 | The refusal text in `quad_lane.rs` still names a fold and omits the new causes | A7 NOTE, BY-INSPECTION (no label given); also style Q4 | none | UNILATERAL (A) | doc-or-claim |
| 17 | Corner touches can use up the four moves that `best` and `refined` allow | style Q7, ungraded | none | UNILATERAL (A) | code |
| 18 | The closed-channel seam row does not redden under its own "Breaks if" | none | B6 NOTE, DEMONSTRATED | UNILATERAL (B) | test-gap |
| 19 | `Crosses` is said of a ring outside its outline, which its docs do not cover | none | B7 NOTE, BY-INSPECTION; also style Q5 | UNILATERAL (B) | doc-or-claim |
| 20 | The proof's "fails only" sentence omits folds and a sheet that comes near itself | none | B9 NOTE, BY-INSPECTION; also style Q5 | UNILATERAL (B) | doc-or-claim |
| 21 | Cost grows about with the square of the edges up to 256 | none | B10 NOTE, DEMONSTRATED (debug build only) | UNILATERAL (B) | code |
| 22 | `piece_length`, the constants and the ellipse argument are duplicated from `turn.rs` | none | style Q1, ungraded | UNILATERAL (B) | code |
| 23 | Unnamed slacks that decide (`1e-12` twice, `1.0 - 1e-4`) | none | style Q2, ungraded | UNILATERAL (B) | code |
| 24 | `HALVED` names two unrelated bounds; `side.rs` has its own `bezier` and `hull` | none | style Q7, ungraded | UNILATERAL (B) | code |
| 25 | Timings recorded in `.config/nextest.toml` are never taken again | none | style Q6, ungraded | UNILATERAL (B) | process |
| 26 | `RingRun`'s doc names the cylinder alone while `refusal_routes.rs` still cites it | none | style Q4, ungraded | UNILATERAL (B) | doc-or-claim |

26 rows: 14 BILATERAL, 3 UNILATERAL (A), 9 UNILATERAL (B).

### Judgements

- **Row 2.** The shapes and the stated causes differ: A has a strip with a room, missed because an edge is looked from at fixed parameters; B has a gear, missed because corners are stepped over, and a corridor with a room. They are one row because both say that the search misses a clear point and that the same claim is false. Split by cause, they would be one unilateral row each, both MINOR.
- **Row 3.** A has one closed edge, whose answer depends on where it starts; B has a second lobe 4ε wide. They are one row because both give `beside`'s reach and the stop at the first side as the cause. A locates the fault in the reading, B in the sentence that describes it. A's style Q5 also gives a limit past 256 edges, which B does not tie to crossings.
- **Row 4.** B alone adds that the `clear_point.rs` sentence "No answer rests on it" is not so. It follows from the same masking, so it has no row of its own.
- **Rows 4 to 7** come from one finding in A and three in B. They are separate rows because each is a different unguarded piece of code.
- **Row 8.** A words it as one name for two meanings, B as a reached search bound reported under the floor's name. Taken as one defect.
- **Row 11.** Both say that the bound is not asked of splines. They part on the result: A holds that the conclusion stands for another reason, B that a face can still meet the wrong read.
- **Row 14.** B records it as disclosed, among its deviations, and not as a fault.
- **Row 15.** B lists hosted CI among what it did not execute. That is about B's own coverage and not about the gate, so the row stays unilateral.
- **Row 19.** A's claim 6 says that `Crosses` was never said falsely in its runs. That addresses the topic and does not raise the remark.
- **Row 21.** A's claim 10 measures cost and calls it linear in the edges. That is a contrary result and not the same remark, so the row stays unilateral.
- **Row 26.** A mentions only that `RingRun` is kept, and not its doc.
- **No row:** remarks that appear only in the claims lists or the deviations, since the table covers the numbered findings and the style lists. These are the ringed folded face (A, claim 8), the deleted rows without a successor (both, claim 9; both name the thin wound band), and the verdicts not compared across the suites (both, claim 7). None carries a severity.

## 2. The tally candidates

none

Neither report raises a MAJOR, so no row meets the first condition. No judgement above changes this.

## 3. Counts

Numbered findings, by the severity that each report gives.

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A: findings | 0 | 4 (A1 to A4) | 3 (A5 to A7) |
| A: wholly unilateral | 0 | 0 | 1 (A6) |
| A: unilateral in part | 0 | 0 | 1 (A7: row 16 is unilateral, row 9 is not) |
| A: of the unilateral, DEMONSTRATED | 0 | 0 | 0 |
| B: findings | 0 | 5 (B1 to B5) | 5 (B6 to B10) |
| B: wholly unilateral | 0 | 0 | 2 (B7, B10) |
| B: unilateral in part | 0 | 0 | 2 (B6: row 18; B9: row 20) |
| B: of the unilateral, DEMONSTRATED | 0 | 0 | 2 (B10, in debug only; B6's part, row 18) |

Unilateral rows from the style lists, ungraded: A 1 (row 17), B 5 (rows 22 to 26). None is DEMONSTRATED.

## 4. Severity divergence

- Row 1: A MINOR (DEMONSTRATED), B NOTE (BY-INSPECTION).
- Row 5: A MINOR, B NOTE; both DEMONSTRATED.
- Row 6: A MINOR, B NOTE; both DEMONSTRATED.
- Row 8: A ungraded (style), B MINOR (DEMONSTRATED).
- Row 9: A NOTE, B MINOR; in each it is a side remark that takes its finding's severity.
- Row 11: A ungraded (claims), B MINOR; both BY-INSPECTION.

The other bilateral rows agree: 2, 3, 4 and 7 at MINOR, 10 at NOTE, and 12, 13 and 14 ungraded in both.
