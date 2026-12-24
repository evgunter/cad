# Blind coding of reviews A and B, PR 10287 at da6a1fa8dd

**One finding is a tally candidate, a unilateral MAJOR of B's (two crossing circles read `Ok` with no meetings in one order); of 32 distinct defects, 11 are bilateral, 14 are A's alone and 7 are B's alone.**

Conventions. X = shown by execution, as the report states it (I re-ran nothing); I = by inspection. "Style" and "claim" (said only in answer to a numbered claim) are not severities of rule 6 and are kept apart. Where a report says one thing at two labels, the higher counts. A general statement that a claim holds is not a raising of the defect that falsifies it: the row is then UNILATERAL and marked †. Paths are `crates/geom-brep/src/curve_pair/` unless said.

## Correspondence

| # | Defect | A | B | Class | Coding |
|---|---|---|---|---|---|
| 1 | `coplanar_circles` drops the centres' offset along the first circle's axis (`pose.rs:2483`), so a tiny leaning circle on a large one's rim reads `Ok(0)` small-first and `Ok(2)` large-first | not raised † (NOTE 1 "zero confirmed misses", NOTE 8 "zero flags"; see U1) | MAJOR 1, X (red row; also on main) | code | UNILATERAL B |
| 2 | The "in the zero" question on a reflection past an end (`pose.rs:1894`) refuses leaning lines that main decides; the body calls them open | MINOR 1, X (red at head, green at merge-base) | MINOR 4 second half, X (differential: all 28 return to answers, none missing) | code | BILATERAL, MINOR/MINOR |
| 3 | The circles' touch adds the slant's greatest value over the whole circle (`pose.rs:2514`), so touching circles that lean apart refuse where main answers 2 | not raised † (NOTE 3 "the slant is counted") | MINOR 2, X (red row) | code | UNILATERAL B |
| 4 | No PR row goes red without that "in the zero" question (the disclosed green mutant) | style S5, X (mutant green); thinks no row can need it | MINOR 4 first half, X (killing row at K = 2.335) | test-gap | BILATERAL, style/MINOR |
| 5 | Mutant dropping the arc's end, `past(b, mirror)`, is green | MINOR 2 (2nd mutant), X, killing row | MINOR 5, X, killing row | test-gap | BILATERAL, MINOR/MINOR |
| 6 | No row pins `owed` comparing the first meeting with *every* other (`pose.rs:3085`) | MINOR 2 (5th mutant), X, green and no killing row found | MINOR 5, X, killing row; also the "last alone" mutant, green, no row | test-gap | BILATERAL, MINOR/MINOR |
| 7 | Mutant asking the line's touch at the trough alone (`pose.rs:1881`) is green | MINOR 2 (1st), X, killing row | not raised | test-gap | UNILATERAL A |
| 8 | Mutant dropping the slant from the circles' touch (`pose.rs:2514`) is green | MINOR 2 (3rd), X, killing row | not raised | test-gap | UNILATERAL A |
| 9 | Mutant dropping the touch's `flat` gate (`pose.rs:1882`) is green: gate unneeded or unpinned | MINOR 2 (4th), X, no killing row | not raised (claim 9: that mutant not split out) | test-gap | UNILATERAL A |
| 10 | The filed row's cure (join a span's two ends) does not cure the other order, and the row seems to name the wrong pair | not raised † (NOTE 7: `meet` refuses "as the filed row says"; the cure itself "I did not run") | MINOR 3, X (cure tried; one implementation) | doc-or-claim | UNILATERAL B |
| 11 | The body says "two found leave none owed" reddens four rows; it reddens five | claim (a line under MINOR 2), X | claim 9, X | doc-or-claim | BILATERAL, claim/claim |
| 12 | A plain run and a box can leave different records (`TouchZero`, `RootSide`), a new place the PR does not mention | not raised | NOTE 6, X | code | UNILATERAL B |
| 13 | `owed` logs its compare outside `first_road` (`pose.rs:3083`), so an open side may stay on the log of a read that answers | NOTE 5, I, unsure | not raised as a defect: claim 5 looked over 13,000 boxes and found it never happens † | code | UNILATERAL A |
| 14 | One box and its member disagree (draw 41, a sub-ε arc), same at the merge-base | NOTE 5, X | not raised † (claim 5: no count disagreed) | code | UNILATERAL A |
| 15 | Three reads give a meeting point more than 1.05 ε off a span in one order, same at the merge-base | NOTE 9, X, not looked into | not raised (see U1) | code | UNILATERAL A |
| 16 | The module docs' ripple argument (`pose.rs:652-664`) is long, and cannot be checked as written | NOTE 4 and S5, I | style, I | doc-or-claim | BILATERAL, NOTE/style |
| 17 | `in_zero` (1961) and `Slant::within_zero` (2030) prove one margin and differ only in their logging | S1, I | style, I | code | BILATERAL, style/style |
| 18 | `Range::extremes`' doc (2897) still says `owed` escalates; `all_roots` does | S4, I | style, I | doc-or-claim | BILATERAL, style/style |
| 19 | `found_run` is subsumed by the touch's question and kept, with no scheduled removal | S3, I | style, I | code | BILATERAL, style/style |
| 20 | "Nothing owed" is partly decided outside `owed`: the touch shortcut is asked and spelt in each caller | S9, I | style ("three spellings"), I | code | BILATERAL, style/style |
| 21 | `one_stretch` names both a free function and a closure in `line_conic` | S2, I | not raised | code | UNILATERAL A |
| 22 | Each new row tries one orientation; the past-an-end row's premise leaves out the case that refuses | S6, I (the omitted case itself X, row 2) | not raised | test-gap | UNILATERAL A |
| 23 | Six refusals are left unexplained in the body and row | S7, I | NOTE 7, X: worked out, and they are rightly undecided | doc-or-claim | BILATERAL, style/NOTE |
| 24 | The 28 leaning refusals have no tracker row, and nothing takes the draw figures again | S7, I | not raised | doc-or-claim | UNILATERAL A |
| 25 | `line_conic` matches `Owed::Other` twice, under a guard that logs, with an early return in the arm | S8, I | not raised (see U3) | code | UNILATERAL A |
| 26 | `owed`'s docs overstate: an open side's root "is offered"; `Neither` says "each root has a meeting" | S10, I | not raised | doc-or-claim | UNILATERAL A |
| 27 | The box row collects each read's escalations and discards them | S11, I | not raised | test-gap | UNILATERAL A |
| 28 | `review3` keeps its assertion by swapping operands, and holds only while that order refuses | S12, I | not raised (see U5) | test-gap | UNILATERAL A |
| 29 | The closed row is dated a day before the sibling that it opened | S13, I | not raised | doc-or-claim | UNILATERAL A |
| 30 | The closure `touch(mirror)` asks nothing about a touch | not raised | style, I | code | UNILATERAL B |
| 31 | The reader-door reason (`pose.rs:1943`) does not cover `first_road`'s new use on a span's place | not raised | style, I | doc-or-claim | UNILATERAL B |
| 32 | The `review3` row's doc says `CurveMeeting`; the pose gives `BoundaryMeeting` | not raised | style, I | doc-or-claim | UNILATERAL B |

No row is contract-API.

## Counts

| | MAJOR | MINOR | NOTE | claim | style | total |
|---|---|---|---|---|---|---|
| Bilateral, at A's label | 0 | 3 | 1 | 1 | 6 | 11 |
| Bilateral, at B's label | 0 | 4 | 1 | 1 | 5 | 11 |
| Unilateral A | 0 | 3 | 3 | 0 | 8 | 14 |
| Unilateral B | 1 | 2 | 1 | 0 | 3 | 7 |

Severity diverges on three bilateral rows: 4 (style / MINOR), 16 (NOTE / style), 23 (style / NOTE).

## Tally candidates (rule 6)

**Row 1, B's MAJOR 1: a candidate, passing (a) to (d), and (e) as far as the reports show.**
- (a) Raised as MAJOR. A never mentions the pose, the projection or an answer that turns on order in `coplanar_circles`.
- (b) Code: a wrong value from `pose.rs:2483`. I read that line, and it does what B says.
- (c) One defect. B's "falsifies claim 1" is the same one.
- (d) A red row and a measured wrong value, `Ok(0)` against `Ok(2)`.
- (e) Neither report shows an interruption or truncation. The dispatch facts of item 4 are not visible to me and are the adjudicator's to confirm.
- For the adjudicator: the line is unchanged from the merge-base, and B says that the defect does not block this merge. Tests (a) to (e) do not ask that, but the rule's closing sentence says "blocking defect".

**Unilateral MAJORs that fail: none.** Row 1 is the only MAJOR in either report.

## Pairings I was unsure of

- **U1, rows 1 and 15.** A's three off-span points appear in one order only and are also on main, which fits row 1's cause (roots placed off the first circle). A gives neither the curve kinds nor a cause, so I kept them apart. If they are one defect, row 1 is BILATERAL (NOTE / MAJOR) and **the tally is empty**. A's three draws would settle it.
- **U2, rows 2 and 4.** Both are B's MINOR 4 and both turn on `pose.rs:1894`. I split them because one is a needless refusal and the other a missing row. On row 4 the reviews disagree: A doubts that the question is ever needed, B shows it is at K = 2.335.
- **U3, rows 20 and 25.** B's "three spellings" also takes in the early return that A's S8 dislikes. I paired it with S9 alone, as the closer match; pairing it with both makes row 25 bilateral.
- **U4, row 23.** B raises the six only to close them. I coded it bilateral since B gives them a numbered NOTE; row 13 stays unilateral since B speaks of it only in a claim's answer.
- **U5, row 28.** B says in claim 7 that `review3` also passes under main's counting. That is another weakness of the same row, which B does not call a defect, so it has no row here.
- **U6, row 6.** B's "last alone" mutant is folded in, as the same unpinned `any`. Counted apart, it adds one unilateral B MINOR.
