# Correspondence of reviews A and B

Coded from the two reports alone. `unnumbered` marks a point that a report makes outside its graded findings, with no severity of its own. DEMONSTRATED and BY-INSPECTION describe the evidence that each report gives; nothing was re-run. A lookup of CI or the tree counts as BY-INSPECTION.

| # | Defect | In A | In B | Match | Severity A | Severity B | Class | Evidence A | Evidence B | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | A viewer test (`drive.rs:86`, feature `app`) still asserts the old rectangle-to-circle refusal, so the `app` row will go red | not raised | 1 | **UNILATERAL (B)** | - | MAJOR | test-gap | - | BY-INSPECTION | The class is the nearest fit: a stale test, not a missing one. B ran the new sentence from Python but did not build or run the test, and labels the finding BY-INSPECTION. A says only that it did not run the viewer. A1 is also a gate red, but a different one. |
| 2 | Two doc links in `skin.rs` point at the deleted `side_curve`, so the doc gate in the lint job goes red | 1 | not raised | **UNILATERAL (A)** | MINOR | - | doc or claim only | DEMONSTRATED | - | Could be classed code, since a gate goes red; the defect itself is in doc comments. B says only that lint has no hosted run at the head (row 29). |
| 3 | An edit that keeps a step but drops one of its pieces does not report `StrandedStrut` (`edit.rs:8571`); the PR body states the wider rule | 2; deviations row 5; claim 5 | 2; deviations row 3; claim 5; rubric | **BILATERAL** | MINOR | MINOR | code | DEMONSTRATED | DEMONSTRATED | Full match. Both add that `StrandedAxis` has the same shape. B alone says that the document tests miss this case. |
| 4 | The refusal says a piece is one the profile "no longer draws" when it never existed, and the edit and load doors accept such a strut | 3; claim 8 | not raised | **UNILATERAL (A)** | MINOR | - | code | DEMONSTRATED | - | B quotes the same sentence for a piece that did go away (B2), and for its article (row 20), and never says that it is untrue. B claim 8 calls refusals "held where followed". |
| 5 | Struts that end on an edge two sections share are refused as a "kernel defect ... report it" | 4; claim 8 | not raised | **UNILATERAL (A)** | MINOR | - | code | DEMONSTRATED | - | A thinks it probably predates the PR, and did not run it on main. |
| 6 | No test fails when the match's pieces are left out of the loft's content key (a stale body) | 5, fault 1; claim 8 (memo coverage) | not raised | **UNILATERAL (A)** | MINOR | - | test-gap | DEMONSTRATED | - | A5 is one numbered finding with four separate gaps; it is split here into rows 6 to 9. |
| 7 | No test fails when `StrutFault::LoopsApart` is never raised | 5, fault 2 | not raised | **UNILATERAL (A)** | MINOR | - | test-gap | DEMONSTRATED | - | Tension with B style 2, which calls this check a duplicate of `MatchError::NoSuchLoop`; A's planted fault says that without it the strut is taken for the first loop. See row 41. |
| 8 | No test fails when a carried strut keeps its source's index id (a split of a loft on a repeated hole) | 5, fault 3 | not raised | **UNILATERAL (A)** | MINOR | - | test-gap | DEMONSTRATED | - | B says that split is covered by the unit's own test only, as a limit of its review and not as a gap. |
| 9 | No test holds how the match refusal names loops where there is a hole; the deleted refusal test held it | 5, fault 4; claim 8 (loop numbering) | 5, second bullet (`the_sentence_over_holes_and_three_sections`) | **BILATERAL** | MINOR | MINOR | test-gap | DEMONSTRATED | BY-INSPECTION | PARTIAL. A: loop numbered canonically and not as written. B: the sentence over holes and three sections. Coded bilateral because both trace to the same deleted coverage; the three-section part is B's only. |
| 10 | No test holds the names said of unlabelled and twin profiles since the deletion | not raised | 5, second bullet (`the_names_said_of_unlabelled_and_twin_profiles`) | **UNILATERAL (B)** | - | MINOR | test-gap | - | BY-INSPECTION |  |
| 11 | No document test holds that a `circle_split` at the corners lofts to the square `in_order` | not raised | 5, first bullet | **UNILATERAL (B)** | - | MINOR | test-gap | - | BY-INSPECTION | B ran the loft and it builds; the gap itself is by inspection. |
| 12 | No test of the unit pins where a `Vertex` end lands on a loop drawn clockwise (`vertex_at`; mutant survives) | not raised | 4; rubric | **UNILATERAL (B)** | - | MINOR | test-gap | - | DEMONSTRATED | Not one of A's four planted faults. |
| 13 | `Maintenance` in the Python stub leaves out `stranded_strut`, in the list for `variant` and in the class doc | 6; claim 7 | 3, first part | **BILATERAL** | MINOR | MINOR | doc or claim only | DEMONSTRATED | DEMONSTRATED | Full match. |
| 14 | The Python `stranded_strut` rows have no accessor for which strut, section or piece, so they cannot be told apart | not raised | 3, second part | **UNILATERAL (B)** | - | MINOR | contract-API | - | DEMONSTRATED | Split from row 13: correcting the stub would not cure it. |
| 15 | A deleted test was red on main and tracked, and the PR body does not say so; its tracker row still cites it with no note | 7, first two bullets; deviations row 4 | not raised | **UNILATERAL (A)** | MINOR | - | doc or claim only | BY-INSPECTION | - | Evidence is a lookup of CI and the tree. B lists tests lost with the same files, and does not mention the red. |
| 16 | Two tracker rows still say that `validate_loft` refuses mismatched sections by `SectionShapeMismatch` | 7, third bullet | not raised | **UNILATERAL (A)** | MINOR | - | doc or claim only | BY-INSPECTION | - |  |
| 17 | Three places (`REFERENCES.md:270`, `program.rs:3295`, `validate.rs:1564`) still say that a loft pairs position `k` of every section | 8 | not raised | **UNILATERAL (A)** | MINOR | - | doc or claim only | BY-INSPECTION | - | Shares a cause with row 1, which both reports name: the PR body's sweep searched symbols and could not match prose. The places missed are different, so they stay two rows. |
| 18 | A circle its author split in two is called "(a circle, read as two arcs)" (`say_match_site`) | 9; claim 8 | 5, third bullet; style 5; rubric | **BILATERAL** | MINOR | MINOR | code | DEMONSTRATED | DEMONSTRATED | Full match. B raises it again as style. |
| 19 | The refusals and reports count from two bases: struts and sections from 1, loops, vertices and pieces from 0; one strut is 3 in one place and 4 in another | not raised | 6; style 6 (first half); "What using it showed" | **UNILATERAL (B)** | - | MINOR | code | - | DEMONSTRATED | A S2 (row 37) is a different numbering clash: which things are counted, not the base. |
| 20 | The refusal reads "at a piece 1 that Profile ..." (stray article) | not raised | 6, third bullet | **UNILATERAL (B)** | - | MINOR | taste | - | DEMONSTRATED | A quotes the same wording without comment. |
| 21 | The refusal now counts a circle's two arcs, against an earlier ruling that it counts nothing the author did not write; not reported | not raised | deviations row 7; MAJOR 1 last bullet; MINOR 5 | **UNILATERAL (B)** | - | MINOR | contract-API | - | DEMONSTRATED | Severity is a choice: B gives it none of its own, and cites it under both MAJOR 1 and MINOR 5. Coded MINOR, as a matter for a deliberate choice. A lists circle joints counting as vertices, as a reported deviation, and does not raise the refusal's wording. |
| 22 | `EndNotWithin` advises ending the strut at the vertex, and following it gives `EndsShared` | 10; claim 8 | not raised | **UNILATERAL (A)** | NOTE | - | code | DEMONSTRATED | - | B read `EndNotWithin` and says that it did not follow it. |
| 23 | `EndUndecided` and `EndsUndecided` say "section 1" where the other match refusals name the profile | 11 | not raised | **UNILATERAL (A)** | NOTE | - | code | DEMONSTRATED | - |  |
| 24 | `NODE_ERROR_KIND` lists `LoftStrut` twice | 12 | not raised | **UNILATERAL (A)** | NOTE | - | code | BY-INSPECTION | - | In test code. |
| 25 | Inserting a corner in a side can move an untouched corner's strut to the new corner, and the refusal then asks for the wrong one | 13 | not raised | **UNILATERAL (A)** | NOTE | - | contract-API | DEMONSTRATED | - | Partial CONTRADICTION: B inserted a corner with every step kept and reports that the refusal is for the new corner, as part of what held. The two may have put the kept id on different halves. |
| 26 | A strut 2e-8 m from a vertex is accepted, and measuring the body then refuses | 14 | not raised | **UNILATERAL (A)** | NOTE | - | code | DEMONSTRATED | - | Tension: B claim 3 cut a 270 degree arc at 1e-7 and other fractions, and says that none refused. |
| 27 | Square to round to square (a duct) refuses at v-degree 2: the faces change between smooth and cornered along an edge | "What using it showed", first bullet | 7; "What using it showed" | **BILATERAL** | unnumbered | NOTE | code | DEMONSTRATED | DEMONSTRATED | A had a hole in its duct. Same refusal by description. B ties it to an open tracker row. |
| 28 | A wrong-typed `matching` in a file gives only "expected value" | claim 7 | 10, last bullet | **BILATERAL** | unnumbered | NOTE | code | DEMONSTRATED | DEMONSTRATED | PARTIAL on the input: `null` in A, `{}` in B. Same message and same door. |
| 29 | The gate has not run at the head, since the PR is a draft | 1, second bullet | 8; also in MAJOR 1 | **BILATERAL** | unnumbered | NOTE | doc or claim only | BY-INSPECTION | BY-INSPECTION | PARTIAL. A says it inside MINOR 1, as support; B makes it a finding. Both by lookup. |
| 30 | That the remaining reds are also main's was not confirmed at the merge base | not raised | 9 | **UNILATERAL (B)** | - | NOTE | doc or claim only | - | BY-INSPECTION | CONTRADICTION in effect: A ran the merge base, found the same eight documents red on both trees, and says that the claim holds. Both leave unchecked whether the `SAID_DIGEST` change is the loft's tag alone. |
| 31 | Python cannot read a match back (`strut_ids` only, `repr` is a count), so moving one strut means rewriting the whole list | "What using it showed", third bullet | 11, third to fifth bullets; "What using it showed" | **BILATERAL** | unnumbered | NOTE | contract-API | DEMONSTRATED | DEMONSTRATED | Full match on the read-back and `repr`. B adds that `strut_fraction` is not addressable by its word. A does not say how it found this; coded as run, since it quotes the output. |
| 32 | `Node.loft` called in the old shape raises an error that names the wrong argument (`v_degree`) | not raised | 11, first bullet | **UNILATERAL (B)** | - | NOTE | contract-API | - | DEMONSTRATED | A says that leaving the match out is a `TypeError`, as something that held. |
| 33 | `LoftMatch.struts` takes only tuples `(ends, id or None)`, so every new strut must carry a `None` | not raised | 11, second bullet; style 12 | **UNILATERAL (B)** | - | NOTE | contract-API | - | DEMONSTRATED |  |
| 34 | One redrawn step reports one `StrandedStrut` per strut | not raised | 12 | **UNILATERAL (B)** | - | NOTE | contract-API | - | DEMONSTRATED |  |
| 35 | In the viewer the recourse "match them with `struts`" names something the loft tool does not offer | not raised | 13; claim 1; deviations row 2 | **UNILATERAL (B)** | - | NOTE | contract-API | - | BY-INSPECTION | B says that the PR reports it, with a row. |
| 36 | The strut-id machinery is a second copy of the section-id machinery, at every layer | S1; rubric | style 1; rubric | **BILATERAL** | style | style | code | BY-INSPECTION | BY-INSPECTION | Full match. |
| 37 | In `LoftError`, `LoopSegment` counts a section's segments and `PinnedSite` counts struts, and both print "segment 2" | S2 | not raised | **UNILATERAL (A)** | style | - | contract-API | BY-INSPECTION | - | Near B6 (row 19) in theme only. |
| 38 | The refactoring's maps are a five-part tuple read by position (`self.maps.3`, `self.maps.4`) | S3 | style 7 | **BILATERAL** | style | style | taste | BY-INSPECTION | BY-INSPECTION | Full match. |
| 39 | `Rim::Point` and the shared-point surface are public with nothing that produces or reads them, and `cut_loop` has an `unreachable!` | S4 | style 3; rubric | **BILATERAL** | style | style | code | BY-INSPECTION | BY-INSPECTION | Full match; B names more of the surface. |
| 40 | `kernel_match` hides a malformed strut and relies on the doors to have refused it | S6 | style 2, last sentence | **BILATERAL** | style | style | code | BY-INSPECTION | BY-INSPECTION | PARTIAL. A: no ends falls to loop 0 by `unwrap_or_default`. B: extra ends are dropped by a zip. Different lines and inputs; coded bilateral as one reliance in one function. |
| 41 | Two checks of one rule, with two sentences (`StrutEnds` and `EndCount`; `LoopsApart` and `NoSuchLoop`) | not raised | style 2 | **UNILATERAL (B)** | - | style | code | - | BY-INSPECTION | See row 7: A's planted fault shows that `LoopsApart` does work of its own. |
| 42 | `Struts::listed` is empty by convention and set in a second step, and `emit_sweep.rs` has an `unreachable!` that rests on it | S5 | not raised | **UNILATERAL (A)** | style | - | code | BY-INSPECTION | - |  |
| 43 | The square-to-round reference (volume, six angle pairs) is written by hand in more than one place | S7 | style 10 | **BILATERAL** | style | style | taste | BY-INSPECTION | BY-INSPECTION | PARTIAL. A: the volume in Rust and again in Python. B: the volume's numbers against the Rust fixture and the document test. Coded bilateral: both are about the one hand-copied reference. |
| 44 | Some reflowed docs read badly, and `Struts` names both the resolved value and the author's list | S8 | not raised | **UNILATERAL (A)** | style | - | doc or claim only | BY-INSPECTION | - |  |
| 45 | Findings A2 and A4 (rows 3 and 5) have no tracker row | S9; 4 | not raised | **UNILATERAL (A)** | style | - | doc or claim only | BY-INSPECTION | - |  |
| 46 | `counted()` stays in `skin.rs`, and `strut.rs` writes the singular and plural inline four times | not raised | style 4 | **UNILATERAL (B)** | - | style | taste | - | BY-INSPECTION |  |
| 47 | `SlotId::StrutFraction` is keyed by list place, so reordering the list re-keys every fraction slot | not raised | style 6 (second half); 6 | **UNILATERAL (B)** | - | style | contract-API | - | BY-INSPECTION | Split from row 19: a matter of identity, not wording. |
| 48 | `wire_loft` now allows `too_many_arguments` | not raised | style 7 | **UNILATERAL (B)** | - | style | taste | - | BY-INSPECTION |  |
| 49 | `Sections` in `emit_sweep.rs` has three bodies of one shape | not raised | style 8 | **UNILATERAL (B)** | - | style | taste | - | BY-INSPECTION |  |
| 50 | A test asserts a constant reference against literals, so it cannot go red with the kernel | not raised | style 9 | **UNILATERAL (B)** | - | style | test-gap | - | BY-INSPECTION |  |
| 51 | `write_naming` is one match of two hundred lines | not raised | style 11 | **UNILATERAL (B)** | - | style | taste | - | BY-INSPECTION |  |
| 52 | Six struts is a lot to write for the most common loft | "What using it showed", second bullet | "What using it showed", second bullet | **BILATERAL** | unnumbered | unnumbered | taste | BY-INSPECTION | BY-INSPECTION | Full match. B adds that the design accepts it until `wrap`. |
| 53 | The author must know which arc of a `circle` is piece 0, and is not told | "What using it showed", second bullet | "What using it showed", second bullet | **BILATERAL** | unnumbered | unnumbered | doc or claim only | BY-INSPECTION | BY-INSPECTION | PARTIAL. A says that the stub is silent; B says only that knowing it is the cost. |
| 54 | Lost with the old refusal: the warning that `in_order` twists where the starts face apart | claim 8 | not raised | **UNILATERAL (A)** | unnumbered | - | code | BY-INSPECTION | - | B5 says that things of worth were lost, and does not name this one. |
| 55 | A polygon's pieces are legs of steps 1 on, which B had to learn from a test | not raised | "What using it showed", third bullet | **UNILATERAL (B)** | - | unnumbered | doc or claim only | - | BY-INSPECTION |  |
| 56 | Naming a side from Python is long, and every user will write the same `end()` helper | not raised | "What using it showed", first bullet | **UNILATERAL (B)** | - | unnumbered | taste | - | BY-INSPECTION |  |
| 57 | That `in_order` counts a `circle`'s joints is not under the PR body's "Deviations" | not raised | deviations row 1 | **UNILATERAL (B)** | - | unnumbered | doc or claim only | - | BY-INSPECTION | A lists the deviation as reported (README and row), and does not mention the PR body. |
| 58 | Claim 6 as dispatched is too wide: a wall from a vertex of one section and within a side of another does not keep main's name | not raised | correction under the deviations | **UNILATERAL (B)** | - | unnumbered | doc or claim only | - | BY-INSPECTION | B says that the code is right. A says that names held and that corner names equal `in_order`'s, without this limit. |
| 59 | The document tests have no struts over more than two sections, and no unlike shapes round a hole | not raised | rubric, test quality | **UNILATERAL (B)** | - | unnumbered | test-gap | - | BY-INSPECTION |  |

## Counts

- Total: 59
- Bilateral: 15, of which partial: 6
- Unilateral (A): 19
- Unilateral (B): 25

| Severity | Unilateral (A) | Unilateral (B) |
|---|---|---|
| MAJOR | 0 | 1 |
| MINOR | 9 | 7 |
| NOTE | 5 | 5 |
| style | 4 | 7 |
| unnumbered | 1 | 5 |

Bilateral, by severity (A / B): MINOR / MINOR: 4; unnumbered / NOTE: 4; style / style: 5; unnumbered / unnumbered: 2.

## Severity divergences

No bilateral row has two different graded severities. In these, one report grades the point and the other makes it with no grade:

- Row 27: A unnumbered, B NOTE. Square to round to square (a duct) refuses at v-degree 2: the faces change between smooth and cornered along an edge.
- Row 28: A unnumbered, B NOTE. A wrong-typed `matching` in a file gives only "expected value".
- Row 29: A unnumbered, B NOTE. The gate has not run at the head, since the PR is a draft.
- Row 31: A unnumbered, B NOTE. Python cannot read a match back (`strut_ids` only, `repr` is a count), so moving one strut means rewriting the whole list.

Row 18 is MINOR in both; B also lists it as style.

## Tally candidates

**None.**

- Row 1 is the only MAJOR in either report. It is UNILATERAL (B) and of class test-gap, but BY-INSPECTION: B did not build the `app` feature, so no red was seen.
- Row 21 is cited by B under MAJOR 1 as well as MINOR 5. It is coded MINOR. If it were read as MAJOR it would meet the other conditions, since B ran the sentence.

## Left out of the table

- Deviations that a report lists only as already reported by the PR, with no complaint: `wrap` and shared points, the ellipse arc, saved documents that do not load, a strut on a repeated side from Python.
- Limits that a report states about its own runs, except B9, which B numbers (row 30). One bears on the other report: B did not compare `in_order` with main by a run, and A did and found it identical.
- A's remark that a rectangle's step id kept on a `circle_split(4)` builds with piece `k` meaning another side: A calls it by design. B says of its own case that nothing is silently re-pointed.
- B's remark that its own probe tests need slow-set rows: it concerns B's branch, not the PR.
