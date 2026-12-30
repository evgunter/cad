# Coding of A and B, PR 10930

Read: A.md and B.md only. "dem" = demonstrated by a run, "insp" = by inspection, as the report says; "insp*" = the report gives no label
and describes no run. Style items carry no severity in either report: coded "unrated", counted as NOTE.

## Bilateral (10)

| # | A | B | Finding | Class | Sev A / B | Dem A / B |
|---|---|---|---|---|---|---|
| 1 | m1 | m6 | `Short` refuses ordinary mouths that flat opens, is listed nowhere, and its words mislead. Bodies differ: A a small chamfer beside the mouth, B a short side between two ends | contract-API | MINOR / MINOR | dem / dem |
| 2 | m2 | m8 | Every `NoSquareEnd` ends "There is no way through yet" though flat (or a thinner wall) works. B adds that `site()` names no wall | contract-API | MINOR / MINOR | dem for `Short`, insp for the rest / dem |
| 3 | m4, style 2 (Q7, depth) | m3, m4, s3 | The second way moves the whole opened face to the deepest foot, so that depth refuses bodies whose ends are clear (`OpeningShallow`; B also `Face` for a hole), against "shows in no answer" | code | MINOR / MINOR | dem / dem |
| 4 | m6, style 1 (Q1, `ends_square`) | m2, s1 | `NoFlatEnd` offers square where square refuses; `ends_square` is a second reading of what the square module decides | contract-API | MINOR / MINOR | dem / dem |
| 5 | m8 | m10, s6 | Surviving mutants; the ruling row is red at 1e-6 only; five `SquareEndBar` reasons have no row. Shared mutant: the foot half of the minimum. A only: snap, `EndRunsOn` zero arm, `FootRound`. B only: `starts`, `one_surface` | test-gap | MINOR / MINOR | dem / dem (reasons: insp in B) |
| 6 | m9 | m12 | `demos/tour/tests/klein.rs` is not formatted at the head, against the body's "fmt" claim | code | MINOR / MINOR | dem / dem |
| 7 | n1 | n1 | The hollow is larger than the union of the kept walls: a wall not at the mouth is cut by its neighbour's end, and O4 does not settle it. Divergence: A says the wall is thinner than t there, B says none is | doc | NOTE / NOTE | dem / dem |
| 8 | n4 | s4 | `moved_walls_cross`'s doc is stale now that the cut runs first and adds strips. B adds step 1 of `shell.rs`'s module doc | doc | NOTE / unrated (NOTE) | insp / insp* |
| 9 | style (Q1, walkers) | s2 | Half-edge walkers are minted again in `square.rs`, `outline.rs`, `shell.rs` | code | unrated / unrated (NOTE) | insp* / insp* |
| 10 | style (Q7, `strips`) | s7 | `strips` is over 200 lines under an allow, the hardest part to check | code | unrated / unrated (NOTE) | insp* / insp* |

No bilateral finding diverges in severity. Findings of the two that touch the same place with opposite verdicts are under the judgement calls.

## Unilateral, A (12)

| A | Finding | Class | Severity | Dem |
|---|---|---|---|---|
| M1 + M2, style (Q3, shallow-tray row), claim 12 ("moot") | The cut hollow crosses itself and is served: a square end runs through the wall across from it (M1), or two ends pass each other over a narrow mouth (M2). Tier 3 and mesh pass, `embedded` says CROSSES. A's stated shared cause: at f64 nothing reads the cut hollow's round strips and walls against each other | code | MAJOR | dem |
| m3 | A shallow drafted tray refuses `Short`, not `OpeningShallow` | contract-API | MINOR | dem |
| m5 | Two opened faces that meet at one vertex never open; advice useless; unlisted | code | MINOR | dem |
| m7 | The second-shell limit is wider than the body and the row tell | doc | MINOR | dem |
| n2 | `SquareEndBar::Edge`'s words do not fit all that it is given for | contract-API | NOTE | insp |
| n3 | `STARTS_AT`'s doc is untrue of an elliptic edge | doc | NOTE | insp |
| style | `EndEdge` names two things | contract-API | unrated (NOTE) | insp* |
| style | `lowest_foot`'s name and doc do not say the deepest, or `None` = flat | doc | unrated (NOTE) | insp* |
| style | `Ends::stays`/`any` and a bool pair carry a three-way choice | code | unrated (NOTE) | insp* |
| style | `first_to_stand` drops the first way's refusal | code | unrated (NOTE) | insp* |
| style | O4's new `NoFlatEnd` sentence does not parse | doc | unrated (NOTE) | insp* |
| style | A 125-column line in `square.rs`'s module doc | doc | unrated (NOTE) | insp* |

## Unilateral, B (9)

| B | Finding | Class | Severity | Dem |
|---|---|---|---|---|
| m1 | A mouth on one tapered (conical) face refuses as "shares an edge with another open face": its own seam | code | MINOR | dem |
| m5 | A hole just under a narrowing mouth refuses `NotValid`; the cut does not read moved edges against the others | code | MINOR | dem |
| m7 | Two ends that meet refuse `OffsetsCross` in untrue words, with keys of faces absent from the operand | contract-API | MINOR | dem |
| m9 | The elliptic refusal reaches a drafted rounded box, further than told | doc | MINOR | dem |
| m11 | A nearly level end refuses `Escalated`, with the wrong way out | contract-API | MINOR | dem |
| n2 | `EndCorner(v)` passes in silence from one wall's foot to the other's | contract-API | NOTE | dem |
| n3 | The PR's 1e-6 and 1.37e-12 rows still read "running" | doc | NOTE | insp |
| s5 | `turns_with` and `square_end` both match surface against carrier | code | unrated (NOTE) | insp* |
| s8 | Test helpers are copied across three new test files | code | unrated (NOTE) | insp* |

## Counts (after dedup)

| | MAJOR | MINOR | NOTE (with unrated) | Total |
|---|---|---|---|---|
| Bilateral | 0 | 6 | 4 | 10 |
| Unilateral A | 1 | 3 | 8 | 12 |
| Unilateral B | 0 | 5 | 4 | 9 |
| All of A | 1 | 9 | 12 | 22 |
| All of B | 0 | 11 | 8 | 19 |

Distinct defects in all: 31. A raised 2 MAJORs under two ids, which count once here (J1).

## Tally candidates

**One: A's M1 + M2** (unilateral, MAJOR, code, demonstrated by execution: measured volumes and `embedded`).
B raised no MAJOR. No MAJOR fails the test; M2 is not a second candidate only because it is merged with M1 (J1).

## Judgement calls

Deciding the candidate count (1):
- **J1. M1 and M2 are one defect.** A says that they "share a cause" and names it, and the dedup rule is by underlying defect. Against: they
  have separate ids, functions and bodies, and asking the depth check on the first way would mend M1 alone. Other way: **2**.
- **J2. M1 is not A's m4 / B's m3** (row 3). A's second style item puts both under one design fault: clearance is asked of the moved face and
  not of the strip. Kept apart: a check missing on the first way, which serves a wrong body, against one too broad on the second, which
  refuses a good one. Other way: the MAJOR is bilateral, **0** (1 if M2 is then split off).
- **J3. M2 is not B's m7.** Both are about ends that meet. B's is a typed refusal in wrong words on flat walls; A's is a wrong body
  served on round ones, and A cites the flat refusal only as a contrast. Other way: **0** with M1 and M2 merged, 1 (M1) with them split.
- **J4. B's claims 2 and 12 are not a mention.** B says that no wrong body was found with narrow mouths and with pockets under a mouth, and
  that "moot" is fair. That is a contrary verdict on the area, and does not raise the defect. Other way: **0**.

Not deciding (the count stays 1 either way):
- J5. A m1 / B m6 are bilateral on the same unlisted `Short` refusal, though the bodies differ. Other way: one more unilateral MINOR each.
- J6. B's m3 and m4 are one, since B says "the cause is m3's". Other way: B has one more unilateral MINOR.
- J7. A n1 / B n1 are bilateral though they disagree on whether a wall is thin. Other way: one more unilateral NOTE each.
- J8. A m7 is unilateral: B mentions the second-shell refusal, but as rightly disclosed. Other way: bilateral MINOR / unrated.
- J9. B m7 is unilateral: A meets `OffsetsCross` in M1, M2 and m5 and never faults its words or keys for ends that meet. Other way:
  bilateral (see J3 for the case where it is matched with M2).
- J10. A m8 / B m10 are one bilateral test-gap, though only one mutant is shared. Other way: extra unilateral MINOR test-gaps each side.
- J11. B's `site()` point stays inside m8. Other way: one more unilateral MINOR for B.
- J12. A's `first_to_stand` style item is kept apart from m4, which it cites. Other way: one NOTE fewer for A.
- J13. Style items are unrated and counted as NOTE. The brief says so only for claims, rubric and deviations.
- J14. Classes of refusal text (contract-API) and of understated extents (doc) are my reading. All are MINOR or lower.
