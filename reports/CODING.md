# Coding of reviews A and B

Judged from the two texts alone. "A5b" is the second part of A's finding 5, and so on. Style-list entries carry no severity in either review, so they are given as "style" with the question and confidence that the review states. `*` marks a DEMONSTRATED / BY-INSPECTION label that the review does not state and that I inferred from its text.

## 1. The correspondence

| # | Defect or remark | A | B | Status | Class |
|---|---|---|---|---|---|
| 1 | The closing section is laid from the run's end vertex and not on its plane, so an island's turn can be read reversed | A1 MAJOR, DEMONSTRATED | B1 MAJOR, DEMONSTRATED | BILATERAL | code |
| 2 | Docs and comments still state the plane's own section (`k` that nothing reads, "exact closure") | style Q2, sure, "matters most", and claim 10; BY-INSPECTION* | last bullet of B1, and style Q5/Q4, sure, "matters most"; BY-INSPECTION* | BILATERAL | doc-or-claim |
| 3 | The plane's point is discarded in the parameter pattern `(_, normal)` | style Q7, likely, "matters most"; BY-INSPECTION* | style Q7, likely; BY-INSPECTION* | BILATERAL | code |
| 4 | The perimeter leaves out the gap from the wave's end to the vertex, so a steep closing is undercharged | A2 MINOR, DEMONSTRATED | none | UNILATERAL (A) | code |
| 5 | The promise row never gives the reader a closing plane (B: or vertices) that stands off | A3 MINOR, DEMONSTRATED | B3 MINOR, DEMONSTRATED (also in B2's first bullet) | BILATERAL | test-gap |
| 6 | The PR's table says that reading the closing as a chord reddens the promise row; it stayed green | A3 (part) MINOR, DEMONSTRATED | none | UNILATERAL (A) | doc-or-claim |
| 7 | The direction of an image's azimuth is unpinned (`l.x.abs()` stays green) | A4 MINOR, DEMONSTRATED | none | UNILATERAL (A) | test-gap |
| 8 | `dropped` passed as 0 stays green | A5a NOTE, DEMONSTRATED | B2b MINOR, DEMONSTRATED | BILATERAL | test-gap |
| 9 | Sides run between image ends and not vertices stays green | A5b NOTE, DEMONSTRATED | B2a MINOR, DEMONSTRATED | BILATERAL | test-gap |
| 10 | `l.y` dropped from the wave stays green | A5c NOTE, DEMONSTRATED | none | UNILATERAL (A) | test-gap |
| 11 | The anchor `at` is unpinned (azimuth or height set to 0 stays green) | none | B2c MINOR, DEMONSTRATED | UNILATERAL (B) | test-gap |
| 12 | The PR's table says that dropping the anchor's azimuth reddens rows; B's mutant did not | none | B2c (part) MINOR, DEMONSTRATED | UNILATERAL (B) | doc-or-claim |
| 13 | `LoopTurnWhy::Narrow` is public surface for a state that no body reaches | A6 NOTE, DEMONSTRATED | style Q7, unsure; BY-INSPECTION* | BILATERAL | contract-API |
| 14 | The later refusal gives a person nothing to act on | A7 NOTE, DEMONSTRATED | B4 NOTE, DEMONSTRATED | BILATERAL | contract-API |
| 15 | The later refusal's sentence has no row | A7 (part) NOTE, BY-INSPECTION* | none | UNILATERAL (A) | test-gap |
| 16 | Shallow slabs give `classification invariant violated` refusals, pre-existing | A8 NOTE, DEMONSTRATED | none | UNILATERAL (A) | code |
| 17 | `WallRegion::turn`'s doc understates how short the quoted distance is | none | B5 NOTE, BY-INSPECTION | UNILATERAL (B) | doc-or-claim |
| 18 | What holds a vertex within ε of the wall is not stated, and may be 2ε | none (see below) | B6 NOTE, BY-INSPECTION | UNILATERAL (B) | doc-or-claim |
| 19 | The `system-libm-calls` gate is red | Deviations, no severity; BY-INSPECTION* | B7 NOTE, BY-INSPECTION* | BILATERAL | process |
| 20 | The long comment in `flat_run_turn` rests on how another file lays the closing | style Q2, likely; BY-INSPECTION* | style Q2, sure, "matters most"; BY-INSPECTION* | BILATERAL | doc-or-claim |
| 21 | `a_closing_of_no_length_refuses` also accepts `Ok(Positive)` | style Q3, sure; BY-INSPECTION* | style Q3, sure; BY-INSPECTION* | BILATERAL | test-gap |
| 22 | Lines left past the wrap (`RingRunTurn`'s doc; A also names a DESIGN paragraph) | style Q7, unsure; BY-INSPECTION* | style Q8, sure; BY-INSPECTION* | BILATERAL | doc-or-claim |
| 23 | `Unrolled` copies a cylinder's frame, and has its own inverse chart map | style Q1, likely; BY-INSPECTION* | none | UNILATERAL (A) | code |
| 24 | `WallClosing` and `RunClosing` are two enums for one idea | style Q1, unsure; BY-INSPECTION* | none | UNILATERAL (A) | code |
| 25 | `loop_winding.rs`'s header contradicts itself on which sites it serves | style Q5, unsure; BY-INSPECTION* | none | UNILATERAL (A) | doc-or-claim |
| 26 | `LENGTH_PIECES = 32` has no reason beside it | style Q7, unsure; BY-INSPECTION* | none | UNILATERAL (A) | doc-or-claim |
| 27 | Findings 1 to 3 are one class, to be looked for next in the spline unit | style "Class", no confidence; BY-INSPECTION* | none | UNILATERAL (A) | process |
| 28 | `Wave` is a second home for a harmonic image's value, length and area | none | style Q1, unsure; BY-INSPECTION* | UNILATERAL (B) | code |
| 29 | Two measurements are quoted with no register | none | style Q6, likely; BY-INSPECTION* | UNILATERAL (B) | doc-or-claim |

29 rows: 12 BILATERAL, 11 UNILATERAL (A), 6 UNILATERAL (B).

Judgements on whether two findings are one defect:

- **Rows 1 and 4.** A says that A2 has the same cause as A1, and that one trial change turned both of its rows green. I kept them apart because the wrong quantity differs (the perimeter, not the placement). B raises no undercharge; it says only that, after its own fix, the gap to the vertex is a chord that `Region` handles. If the two were merged, row 4 would go into BILATERAL row 1. The tally is the same either way.
- **Rows 1, 2 and 3.** The stale docs and the discarded point follow from the defect of row 1. Both reviews also list them separately as style, so they have rows of their own. Both reviews' "silent" deviation (the body says that the closing section stays exact) is folded into row 1.
- **Rows 5 and 9.** B2's first bullet names both the green mutant and the promise row's blind spot. The mutant is row 9, and the blind spot is row 5 with B3.
- **Rows 6 and 12.** Each disputes the PR's mutant table, but over a different mutant, so they are two rows.
- **Row 18.** A's claim 1 names the same premise and reports it held, checked by reading and "not at every site". A raises no doubt about it, so I coded it UNILATERAL (B). Read as a mention, it would be BILATERAL.
- **Row 22.** The shared item is `RingRunTurn`'s doc line. The DESIGN paragraph is A's alone and has no row of its own.
- **Rows 23 and 28.** Both are Q1 remarks on duplication, about different types and different originals, so they are two rows.
- **Row 16.** B reports a pre-existing `JoinDesync` refusal on both trees. Its message and its bodies differ and it is already filed, so I did not match it.

Remarks made only in the claims, execution or deviations sections have no row, unless they match a numbered finding or a style entry.

## 2. The tally candidates

None. Each review has one MAJOR, and they are the same defect (row 1, BILATERAL).

## 3. Counts

By numbered finding. A finding is unilateral here only if no part of it is matched.

| | Findings | Unilateral | Of those, DEMONSTRATED |
|---|---|---|---|
| A MAJOR | 1 | 0 | 0 |
| A MINOR | 3 | 2 (A2, A4) | 2 |
| A NOTE | 4 | 1 (A8) | 1 |
| B MAJOR | 1 | 0 | 0 |
| B MINOR | 2 | 0 | 0 |
| B NOTE | 4 | 2 (B5, B6) | 0 |

Four findings are matched in part and also hold an unmatched part: A3 (row 6), A5 (row 10), A7 (row 15) and B2 (rows 11 and 12).

By table row, with those parts counted separately and style entries left out (row 2 counts as style for both):

| | Rows | Unilateral | Of those, DEMONSTRATED |
|---|---|---|---|
| A MAJOR | 1 | 0 | 0 |
| A MINOR | 4 | 3 (rows 4, 6, 7) | 3 |
| A NOTE | 7 | 3 (rows 10, 15, 16) | 2 (rows 10, 16) |
| B MAJOR | 1 | 0 | 0 |
| B MINOR | 5 | 2 (rows 11, 12) | 2 |
| B NOTE | 4 | 2 (rows 17, 18) | 0 |

Style entries with no match: A 5 (rows 23 to 27), B 2 (rows 28 and 29).

## 4. Severity divergence

Both graded:

- Row 8 (`dropped`): A NOTE, B MINOR.
- Row 9 (sides from vertex to vertex): A NOTE, B MINOR.

One graded and the other not:

- Row 13 (`Narrow`): A NOTE, B a style entry.
- Row 19 (the red gate): A an ungraded deviation, B NOTE.
- Row 2 (stale docs): A a style entry and a claim, B a style entry and also a bullet inside its MAJOR.

Neither graded, but the emphasis or confidence differs:

- Row 3 (`(_, normal)`): "matters most" in A, not in B.
- Row 20 (`flat_run_turn`'s comment): "matters most" and sure in B, likely in A.
- Row 22 (long lines): unsure in A, sure in B.
