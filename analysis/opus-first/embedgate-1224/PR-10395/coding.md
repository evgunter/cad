# PR 10395: blinded correspondence coding

Sources: `A.md`, `B.md` and `protocol.md` (rules 5 to 7) in this directory, and nothing else. Neither report's claims were checked against the code.

Verdicts: A **APPROVE-WITH-FIXES**; B **APPROVE-WITH-FIXES**. Both name head a202aef91d.

## 1. Findings

DEM = the report ran something that shows it; INSP = by inspection. "Style" = raised only in the report's style section, with no severity label. Style points that do not say how they were found are coded INSP. A labelled finding that makes two separable points is split, and each part keeps the label.

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | No row holds `alone`'s vertex check (`injective.rs:2729`): weakened, all four new rows stay green, and the `…_is_not_asked` row shows only "not certified". A: MINOR 2, Q3. B: MINOR 2, Q3, claim 9 table | MINOR | MINOR | DEM | DEM | BILATERAL |
| 2 | The README's *Not yet* links no tracker row; the gaps sit only in this PR's own row, which closes with it. A: MINOR 4, Q6. B: MINOR 4 (last bullet), Q6 | MINOR | MINOR | INSP | INSP | BILATERAL |
| 3 | Stale comment at `clearance.rs:4020`, "is asked twice". A: NOTE 6 (first bullet), Q4. B: NOTE 6 | NOTE | NOTE | INSP | INSP | BILATERAL |
| 4 | `vertex_rect` and `strip_rect` duplicate the hull, with two spellings of certified-and-finite. A: Q1, second. B: Q1, first; Ratings | Style | Style | INSP | INSP | BILATERAL |
| 5 | The `Rect` alias is not used by `strip_rect`, `Piece::rect`, `Piece::grown`. A: Q1, first (adds that it is a second name for `ChartRect`). B: Q1, second | Style | Style | INSP | INSP | BILATERAL |
| 6 | `to_vertex`'s doc is long for its code. A: Q2. B: Q2 | Style | Style | INSP | INSP | BILATERAL |
| 7 | An existing slow row, `the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`, now reads `Embedded` where it pins `Depth`; not re-pinned or mentioned, and its doc and two open tracker rows are out of date. A: MINOR 1, Q4 | MINOR | - | DEM | - | UNILATERAL A |
| 8 | Cost on a body it never answers (the poked-crown row), about a quarter more time, unstated in the PR body and tracker. A: MINOR 3. B measures the same row under claim 7 but calls the cost cheap and raises no finding (see section 2) | MINOR | - | DEM | - | UNILATERAL A |
| 9 | "Asking from more cells concedes no more" holds for where a point lies, not for which bodies pass: a body that used to refuse can now read `Embedded`. A: NOTE 5 | NOTE | - | DEM | - | UNILATERAL A |
| 10 | The comment at `clearance.rs:9653` leaves out growing to a vertex. A: NOTE 6 (second bullet) | NOTE | - | INSP | - | UNILATERAL A |
| 11 | No row has a curved edge on a plane face, and "Not covered" does not say so. A: NOTE 7. B lists such edges only as outside its own oracle (Not checked) | NOTE | - | INSP | - | UNILATERAL A |
| 12 | The new body row skips empty results, so a regression to `Empty` would pass. A: NOTE 8, Q3 | NOTE | - | INSP | - | UNILATERAL A |
| 13 | The new body row and the row in #7 ask the same question, each with its own pair budget and child-process harness. A: Q1, third | Style | - | INSP | - | UNILATERAL A |
| 14 | `near.edges.is_empty()` in `alone` can never be false. A: Q7. B reports only that turning the shared-edge check off reds nothing, as the PR body says | Style | - | INSP | - | UNILATERAL A |
| 15 | `a_pair_beside_a_vertex_two_faces_share_alone_…` (`clearance.rs:19061`) no longer goes red for the break it names, `as_near` dropping the vertex; other such rows may be disarmed too. B: MINOR 1, Q4 | - | MINOR | - | DEM | UNILATERAL B |
| 16 | `to_vertex`'s doc is wrong about a face that touches itself at V: `present_plane` does present it (`injective.rs:2694-2697`). B: MINOR 3, Q2 | - | MINOR | - | DEM | UNILATERAL B |
| 17 | The README says cells grow to the shared edge or vertex, but a line edge off a plane is skipped and *Not yet* covers only the vertex. B: MINOR 4 (first two bullets), Q5 | - | MINOR | - | INSP | UNILATERAL B |
| 18 | The stated concession leaves out the module docs' exception, the sliver past an unspelled rim (`injective.rs:2699-2704`). B: NOTE 5 (labelled by inspection, with a supporting measurement) | - | NOTE | - | INSP | UNILATERAL B |
| 19 | Certification can depend on face order, in 0 to 0.08% of queries per run; never unsound. B: NOTE 7 | - | NOTE | - | DEM | UNILATERAL B |
| 20 | `to_vertex_rows.rs` repeats `Face`, `dot`, `along` and common-line code from `cut_corner_rows.rs`. B: Q1, third | - | Style | - | INSP | UNILATERAL B |
| 21 | The 59-test table has no register that retakes it. B: Q6 | - | Style | - | INSP | UNILATERAL B |
| 22 | The walk asks `strip`, the cells, then `to_vertex`, in two places; one step might read better. B: Q7 | - | Style | - | INSP | UNILATERAL B |
| 23 | The same timing comment is pasted twice in `.config/nextest.toml`. B: Q8 | - | Style | - | INSP | UNILATERAL B |

## 2. Contradictions

1. **Cost on the poked-crown row (#8).** A: 879,726 asks in a 300 s run, none answered, 61.5 s in `to_vertex`, a MINOR. B: 70 grown pairs built, none certified, 1.7 times the pairs' own readings, under "Cheap". Both agree it certifies nothing there. "Asks" and "pairs built" may be different counts, and neither report says B's run was the same length. The judgements differ either way.
2. **How often it runs and answers in topo's fast set.** A: 1,182 asks, 28 answers, 0.03 s. B: 4,572 splits, 2 certified, about 14 ms. The ask counts may be taken at different points; the reports do not explain 28 against 2. Both found no conflict with `shown_to_cross`, so that check rests on 28 pairs in A and 2 in B.
3. **Whether the stated concession matches what was measured (#16, #18).** A: the concession is "stated plainly and matched what I measured", with a peak of 0.46 of ε over the lesser sine, pinched faces left out. B: the doc leaves out an exception, with a peak of 1.12 ε for reach times sine, and is untrue about self-touching faces. The draws differ, so the two peaks can both be right; the judgements of the doc differ.

Apparent only:
- A certified 64 pairs that share a run inside both cells; B's claim 4 says none of about 190,000. A's 64 all have a lift between 0 and ε, and it certified none at lift 0. B reports its lifted faces separately, under claim 1, where about 24,000 grown certificates covered a common run. Both call this the allowed concession.
- A has rows red at this head (#7, and three that fail with growing on or off). B says nothing was red without a mutant, bar one its logging tripped. B did not run the slow sets beyond "the two corner rows", which it does not name, so whether it ran #7's row cannot be told.

## 3. Ratings

| Rubric | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 4 | 4 |

B's lower test rating cites #1 and #15; A did not raise #15.

## 4. Counts

As each report labels them:

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 0 | 4 | 4 |
| B | 0 | 4 | 3 |

By row of section 1 (a split finding counts once per row):

| | MINOR | NOTE | Style | Total |
|---|---|---|---|---|
| BILATERAL | 2 | 1 | 3 | 6 |
| UNILATERAL A | 2 | 4 | 2 | 8 |
| UNILATERAL B | 3 | 2 | 4 | 9 |

23 distinct findings: 6 bilateral, 17 unilateral. The severities agree on every bilateral row. Neither report raises a MAJOR, so there is no demonstrated MAJOR on either side. Demonstrated unilateral MINORs: A 2 (#7, #8), B 2 (#15, #16).
