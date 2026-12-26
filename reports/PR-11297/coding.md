# Correspondence of reviews A and B, PR 11297

DEM = DEMONSTRATED, INSP = BY-INSPECTION. "unrated" = raised outside the numbered findings, with no severity. Remarks seen while driving the panel are coded DEM.

| # | Defect | A (no., severity) | B (no., severity) | Code | Class | Demonstrated | Tally | Note |
|---|---|---|---|---|---|---|---|---|
| 1 | Removing pair 1 or 2 of a three-pair mate whose parts' angles have parted turns/throws the copy off, silently (`opening_senses` falls to the kind's `opposed`) | 1; claim 3; body's "lose a pair": MAJOR | not raised | UNILATERAL (A) | code | A DEM; B - | YES | B's claim 3 says removals "Held"; it raised no defect and did not say it tested leaning parts. |
| 2 | Refused text in a removed pair's offset moves to the pair that is left, and its `Create variable` offer writes it there | 2; claim 7: MAJOR | not raised | UNILATERAL (A) | code | A DEM; B - | YES | ARGUABLE: B's claim 7 names the same area (typed text across a renumbering, drafts.rs:2832-2846) but judges it "likely right, unsure", noting only that it "still has no row". B looked and did not raise the defect: narrower reading, no match. |
| 3 | A joined pair that opens "the way it stands" buries the block in the wall when the picked face looks away or is square (tie goes `flush`) | 3; claim 5: MINOR | not raised | UNILATERAL (A) | code | A DEM; B - | no | ARGUABLE against row 4: same opening rule, other symptom and trigger; B says "never buried". Kept apart. |
| 4 | The order of the first two pairs changes the result (side or front first leaves the block upside down or off the plate); body says either order works | not raised | 1; claim 5: MINOR | UNILATERAL (B) | code | A -; B DEM | no | ARGUABLE against row 3; kept apart. |
| 5 | "Adds nothing" (and the advice to add an assertion) is said of parallel pairs that contradict | 4: MINOR | 3: MINOR | BILATERAL | code | A DEM; B INSP | no | Same lines, one_mate.rs:628-636. B cites the author's own row. |
| 6 | Under 1e-6 rad an angle is called a distance (`differ` drops angles under `LEVEL`, whose comment says it decides nothing) | 5: MINOR | not raised | UNILATERAL (A) | code | A DEM; B - | no | ARGUABLE: B's style Q2 calls `LEVEL` absolute and unrelated to the tolerance, without this wrong message. See row 44. |
| 7 | False refusal when picking an edge of a face that is a named plane (`along_an_edge` does not see through a variable) | 6: MINOR | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 8 | Once a sense is turned, the refusal gives a wrong angle (177° for 3°) and blames the parts' own angles | 7: MINOR | not raised | UNILATERAL (A) | code | A DEM; B - | no | ARGUABLE against row 10: same sentence, other trigger. Kept apart. |
| 9 | The same refusal names one mate as both sides ("with mate 1 in place, what mate 1 pair 2 brings together") | 7 (second half): MINOR | not raised | UNILATERAL (A) | code | A DEM; B - | no | Message wording. |
| 10 | Picking an already-used face again is refused as "90° apart, because the two parts' own angles differ", when none differ | not raised | 4: MINOR | UNILATERAL (B) | code | A -; B DEM | no | ARGUABLE against row 8; kept apart. |
| 11 | A refused draft still shows "3 number(s) on freedoms the mates now fix go", though nothing changes | Using it: unrated | 4 (second half): MINOR | BILATERAL | code | A DEM; B DEM | no | B adds a zero slide and "not measured" under the same draft. |
| 12 | Press `flush` then `opposed`, then pick two faces: the first mate is re-seated and the rest lost without notice (filed row 2, ranked too low) | 8; claim 12: MINOR | 2; claims 7, 12: MINOR | BILATERAL | code | A DEM; B DEM | no |  |
| 13 | Ten planted faults in the panel's new parts stay green (status line, whole-offset field, "apart" line, reload senses and focus, and others) | 9; claim 11: MINOR | not raised | UNILATERAL (A) | test-gap | A DEM; B - | no | ARGUABLE against row 14: both say panel faults go uncaught, but no planted fault is common. Kept apart. |
| 14 | Three planted faults stay green (1e-12 filter off, `chooses_sense` without `mate_is_whole`, `together` without `settled`) | not raised | 6; claim 11: NOTE | UNILATERAL (B) | test-gap | A -; B DEM | no | ARGUABLE against row 13; kept apart. |
| 15 | Status line says a slide is no longer set while the panel shows the same slide; a variable there is frozen to its number | 10: NOTE | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 16 | An offset expression on a removed pair is not said to go, though README says each one is | 11: NOTE | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 17 | The body's limit on a flag of two faces is false: an edge pick lands and keeps its place | 12; claim 10: NOTE | not raised | UNILATERAL (A) | doc-or-claim | A DEM; B - | no | B repeats the limit as true (Q6) and marks it "not checked". |
| 18 | The assertions for that flag case were deleted and nothing known holds it | 12 (second half): NOTE | not raised | UNILATERAL (A) | test-gap | A INSP; B - | no |  |
| 19 | A `flag` row picked beside a rest is held whole and the rest becomes pair 3, against README; `landed` follows neither row | 13: NOTE | not raised | UNILATERAL (A) | code | A DEM; B - | no | That standing text would pass to the wrong pair is by inspection. |
| 20 | CI has not really run: "gate ok" is green with every test job skipped on the draft | 14: NOTE | Verdict: unrated (condition) | BILATERAL | doc-or-claim | A DEM; B DEM | no | Process finding; both observed the check runs. |
| 21 | With an offset on the plane mate, `finer_mate` returns a mate that does not hold `by`; finer.rs:296-298, the .pyi and doc.rs still say it holds both | not raised | 5; Style Q5; claim 9: MINOR | UNILATERAL (B) | contract-API | A -; B INSP | no | A's claim 9 says offsets land with the edge on the line, the opposite reading. |
| 22 | Noise numbers in fields after a removal or re-seat (0.29999999999999993 rad) | not raised | 7: NOTE | UNILATERAL (B) | code | A -; B DEM | no |  |
| 23 | A pair picked again on the same two faces writes an undo step and another bundle | not raised | 8: NOTE | UNILATERAL (B) | code | A -; B DEM | no |  |
| 24 | A retired constant is said only when the count of values shrinks, so a swapped freedom's number would go unsaid | not raised | 9; claim 4: NOTE | UNILATERAL (B) | code | A -; B INSP | no |  |
| 25 | The viewer keeps its own account of how each kind behaves (`stand_off_whole`, Pivot/Frame test in `loaded_rows`) | Claim 8: unrated | 10; claim 8: NOTE | BILATERAL | code | A INSP; B INSP | no | B also lists `coarser`, `opened_beside` and the CutOf map. |
| 26 | one_mate.rs:25-27 says "this module holds no account of its own", which is false | not raised | Style Q5: style (starred) | UNILATERAL (B) | style | A -; B INSP | no | The comment only; the tables are row 25. |
| 27 | A click that lands on an edge turns the row into an `axis` that cannot take the next face | Using it: unrated | Using it: unrated | BILATERAL | code | A DEM; B DEM | no |  |
| 28 | "slide along the line" with no line drawn | Using it: unrated | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 29 | Pairs 2 and 3 share one blue mark | Using it: unrated | Using it: unrated | BILATERAL | code | A DEM; B DEM | no |  |
| 30 | A removal made while a half pair stands is not landed, and nothing says so | Using it: unrated | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 31 | Rest, then a corner on a corner, still gets the door's raw text | Using it: unrated | not raised | UNILATERAL (A) | code | A DEM; B - | no |  |
| 32 | The bottom needs an orbit that then hides the plate's top | not raised | Using it: unrated | UNILATERAL (B) | code | A -; B DEM | no |  |
| 33 | A green outline stays beside the plate after a landing, unexplained | not raised | Using it: unrated | UNILATERAL (B) | code | A -; B DEM | no |  |
| 34 | "checks: 1 caution" appears after the third pair and the panel says nothing of it | not raised | Using it: unrated | UNILATERAL (B) | code | A -; B DEM | no |  |
| 35 | Every pair row offers all seven kinds | not raised | Using it: unrated | UNILATERAL (B) | code | A -; B DEM | no |  |
| 36 | Header hover says "One flag/frame mate" without explaining it | Style, words: style | Using it: unrated | BILATERAL | style | A DEM; B DEM | no |  |
| 37 | A `RowKey` is a constraint and a position, so it is reused when a pair leaves; each holder patches that separately | Style Q7: style | not raised | UNILATERAL (A) | style | A INSP; B - | no | The class behind row 2. ARGUABLE against row 38, which faults the type's form and not its reuse. Kept apart. |
| 38 | Position tuples and a `Result` do a struct's and an enum's work (`Landed::Written`, `RowKey`) | not raised | Style Q7: style | UNILATERAL (B) | style | A -; B INSP | no | ARGUABLE against row 37; kept apart. |
| 39 | `PairOf` repeats the whole's offset, kind and count on each row by convention | Style Q2: style | not raised | UNILATERAL (A) | style | A INSP; B - | no | ARGUABLE against row 43; kept apart. |
| 40 | `together` is about 140-150 lines doing several jobs with a guess-and-check sense loop | Style Q7: style | Style Q7: style (starred) | BILATERAL | style | A INSP; B INSP | no |  |
| 41 | `heading` and `way` are the same match; the lean `min(a, PI - a)` is written twice | Style Q1: style | not raised | UNILATERAL (A) | style | A INSP; B - | no | One duplication bullet in A. |
| 42 | Two rules choose a sense: `agreeing` within a band, `opened_beside` by sign | Style Q1: style | not raised | UNILATERAL (A) | style | A INSP; B - | no | The structure behind row 1. B's "compute the sense once" is about `together` only (row 40). |
| 43 | Two offsets of one idea (a pair's and `PairOf.offset`/`WholeOffset`), and two "side as written" functions | not raised | Style Q1: style | UNILATERAL (B) | style | A -; B INSP | no | One bullet in B. ARGUABLE against row 39; kept apart. |
| 44 | `1e-12` and `LEVEL = 1e-6` are absolute and unrelated to the document's tolerance | not raised | Style Q2: style | UNILATERAL (B) | style | A -; B INSP | no | ARGUABLE against row 6; kept apart. |
| 45 | placement.rs's header still says a row is a mate and never says pair | Style Q4: style | not raised | UNILATERAL (A) | style | A INSP; B - | no |  |
| 46 | docs/guide/assembly.md's `finer_mate` paragraph lacks the face and its edge | Style Q4: style | not raised | UNILATERAL (A) | style | A INSP; B - | no | B's row 21 names contract text as a class, but not this omission. |
| 47 | finer_mate.rs:462 holds "keeps the copy" only to 1 mm on a 40 mm block | not raised | Style Q3: style | UNILATERAL (B) | test-gap | A -; B INSP | no |  |
| 48 | The random row adopts each pair's sense from the outcome, so it cannot fail on a wrong opening | not raised | Style Q3: style | UNILATERAL (B) | test-gap | A -; B INSP | no |  |
| 49 | Two disclosed limits are not scheduled (a flag's line by an edge; two edges read one way) | not raised | Style Q6: style | UNILATERAL (B) | doc-or-claim | A -; B INSP | no | A lists both as reported deviations, without this complaint. |
| 50 | README uses "cut" unexplained | Style, words: style | Style, words: style | BILATERAL | style | A INSP; B INSP | no |  |
| 51 | "held exactly … only what is still open" is not plain | Style, words: style | not raised | UNILATERAL (A) | style | A INSP; B - | no |  |
| 52 | Other words not plain: "held together", "frame mate, which reads…", "set the turn by its number", README's "A row a pair.", "stood off", "says" | not raised | Style, words: style | UNILATERAL (B) | style | A -; B INSP | no | A calls "held together" plain. |
| 53 | One README paragraph is left unwrapped ("A datum's two mates…") | Style, words: style | not raised | UNILATERAL (A) | style | A INSP; B - | no |  |
| 54 | The PR does not list its 26 planted faults | not raised | Claim 11: unrated | UNILATERAL (B) | doc-or-claim | A -; B INSP | no |  |

## Counts

- Rows: 54
- Bilateral: 10 (rows 5, 11, 12, 20, 25, 27, 29, 36, 40, 50)
- Unilateral to A: 24 (MAJOR 2, MINOR 6, NOTE 5, unrated 3, style 8)
- Unilateral to B: 20 (MAJOR 0, MINOR 3, NOTE 4, unrated 5, style 8)
- Demonstrated unilateral: 24; A 15 (MAJOR 2, MINOR 6, NOTE 4, unrated 3, style 0); B 9 (MAJOR 0, MINOR 2, NOTE 3, unrated 4, style 0)
- Tally rows: 2 (rows 1, 2)
