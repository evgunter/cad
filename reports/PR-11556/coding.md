# Coding of A.md against B.md (PR 11556)

DEM = DEMONSTRATED, INSP = BY-INSPECTION. "unrated" = stated without a severity. "style" as a severity = raised only in the style section.

| # | Defect | A: no., severity | B: no., severity | Code | Class | Demonstrated | Tally |
|---|---|---|---|---|---|---|---|
| 1 | A class of ordinary tool pairs whose cut main builds is refused here (`ToolFuseRefused`); PR body and filed row tell only one, refusal advises only "move the geometry", P2 band too low | 1 (and Q6), MAJOR | 2, MAJOR | BILATERAL | code | A DEM, B DEM | no |
| 2 | The filed row's cause ("their fuse refuses, so the cut does") is incomplete: `Node.union` of the same parts builds, and so does a cut by it | 1 (sub-point), MAJOR by its parent | none | UNILATERAL A | doc-or-claim | A DEM | no (class) |
| 3 | Untold second change to cuts: post over edge, disc across disc, block half over hole now end in "name emission failed"; body's "build now" not so through the document | 2, MINOR | none | UNILATERAL A | doc-or-claim | A DEM | no |
| 4 | A touch away from the seat goes silent where a wall leaves the seat's plane tangentially (round or fillet); the soundness sentence in module head and README is false there; no row has a tangent wall | none (A codes claims 1 and 2 "held") | 1 (and S1), MAJOR | UNILATERAL B | code | B DEM | **YES** |
| 5 | No row holds the new "gave up after placing some" finding: removing the push leaves all green | 3, MINOR | 4, MINOR | BILATERAL | test-gap | A DEM, B DEM | no |
| 6 | Restated row weakened: a cut with the seat on record is no longer asserted to build, and `ToolFuseRefused` is accepted | 4, MINOR | claim 8, unrated | BILATERAL | test-gap | A INSP, B INSP | no |
| 7 | Leaving either or both walls unread turns no whole-body row red; one unit row is the only guard | 5, NOTE | 3 (part), MINOR | BILATERAL | test-gap | A DEM, B DEM | no |
| 8 | Two "breaks if" comments in `parts_whose_rims_meet_rest_quietly.rs` promise what the rows do not catch | none | 3 (and S2), MINOR | UNILATERAL B | doc-or-claim | B DEM | no |
| 9 | Fault "each wall against its own plane" leaves all ten door rows green | none | claim 11 table, unrated | UNILATERAL B | test-gap | B DEM | no (not MAJOR) |
| 10 | The filter "confirmed over an area" can be dropped with no row red, and the head does not say if it is soundness or narrowing | 6, NOTE | none | UNILATERAL A | test-gap | A DEM | no |
| 11 | With an edge-edge record on the pair, a sweep's give-up is not pushed | 7, NOTE | 5 (part), NOTE | BILATERAL | code | A INSP, B INSP | no |
| 12 | With such a record, a second touch of the same two edges is not reported | none | 5 (part), NOTE | UNILATERAL B | code | B INSP | no |
| 13 | The hosted gate has not tested this head (draft; jobs skipped, `gate ok` green) | 8, NOTE | none | UNILATERAL A | doc-or-claim | A INSP | no |
| 14 | Filed row `two-parts-a-clear-gap-apart-are-undecided-once-turned` not reproducible as written; needs the plate and the turn | none | 6, NOTE | UNILATERAL B | doc-or-claim | B DEM | no |
| 15 | Parts off by a few ε give an unhelpful report (63 findings at 5 ε), with no distance stated | newcomer section, unrated | 7, NOTE | BILATERAL | contract-API | A DEM, B DEM | no |
| 16 | A bump touching beside the seat is told "no way through yet" | newcomer section, unrated | none | UNILATERAL A | contract-API | A DEM | no (not MAJOR) |
| 17 | "No way through yet for a designed contact" is shown to someone merely off by a hair | none | 7 (part), NOTE | UNILATERAL B | contract-API | B DEM | no |
| 18 | The head's list of touches asked for leaves out a rim against the inside of a round wall | claim 2, unrated | none | UNILATERAL A | doc-or-claim | A DEM | no |
| 19 | Stale comments at `census.rs:8791` and `curved.rs:22`: still say pass 5′ reads `interiors_meeting` | Q4, style | none | UNILATERAL A | style | A INSP | no |
| 20 | Doc lines in `curved.rs` and `bodies_that_touch_nowhere_hold_no_record.rs` edited without re-wrapping | none | S6, style | UNILATERAL B | style | B INSP | no |
| 21 | The sweeps argument is told in about seven places, which will drift | Q2, style | none | UNILATERAL A | style | A INSP | no |
| 22 | The `Seat` attempt's safety needs every sweep to have run and pushed; only prose holds that | none | S5 (part), style | UNILATERAL B | style | B INSP | no |
| 23 | `beside` repeats the walk inside `Declared::held_on`; `Held::boundary` builds the same relation another way | Q1, style | S3, style | BILATERAL | style | A INSP, B INSP | no |
| 24 | `EndBesideRun` is dropped by its reader, the reason only in a comment elsewhere | Q7, style | S5 (part), style | BILATERAL | style | A INSP, B INSP | no |
| 25 | Backstop: `!meets` applied three times; `seats` is a `OnceCell` shadowed by a closure | Q7, style | none | UNILATERAL A | style | A INSP | no |
| 26 | `a_touch_beside_the_seat_is_said` counts rows plus findings `>= 2`, so an unrelated row could stand in | Q3, style | none | UNILATERAL A | style | A INSP | no |
| 27 | Nothing in the code says that `clear_beside_touch` is a second attempt at the same question | none | S4, style | UNILATERAL B | style | B INSP | no |

## Arguable matches (narrower reading taken)

- **1 / 2.** A's one finding is split: the breadth, advice and band are in both reports, the incomplete cause only in A. If merged, row 2 vanishes. No tally effect (class).
- **4.** S1 is the doc side of B's finding 1, and the missing tangent row is its test side; all one defect. A tested touches and overlaps and reported both claims held, with no mention of tangent walls, so no match is arguable.
- **6.** A cites the file and line, B the test's name. The described change and the surviving guard agree, so taken as one.
- **7 / 8.** Both say that an unread wall is caught by one unit row only. Only B says that the comments overclaim.
- **9.** Could be folded into 7; kept apart because it is a different mutant, which A did not run.
- **11 / 12.** B's finding has two halves; A raises only the give-up.
- **15.** B's "sunk 3 ε" message is folded in, for the same lack (no distance).
- **16 / 17.** The same message, criticised in different situations; not matched. If matched, one bilateral row.
- **19 / 20.** Both may touch the same `curved.rs` doc comment, but one is stale content and the other wrapping.
- **21 / 22.** Both say that prose alone links the reading to the sweeps, but A's defect is the repetition and B's the unenforced precondition. If matched, one bilateral row.
- **26.** Raised as style; it could be classed test-gap. No tally effect.

No row was made for observations given as neutral or as not this PR's: A's advisory length and debug-build time, and the cost figures, which both reports code "held".

## Counts

- Rows: 27
- Bilateral: 8 (1, 5, 6, 7, 11, 15, 23, 24)
- Unilateral to A: 10. MAJOR 1 (2, a sub-point of a MAJOR), MINOR 1 (3), NOTE 2 (10, 13), unrated 2 (16, 18), style 4 (19, 21, 25, 26)
- Unilateral to B: 9. MAJOR 1 (4), MINOR 1 (8), NOTE 3 (12, 14, 17), unrated 1 (9), style 3 (20, 22, 27)
- Demonstrated unilateral: 10. A 5 (2, 3, 10, 16, 18), B 5 (4, 8, 9, 14, 17)
- **Tally rows: 1** (row 4, unilateral to B)
