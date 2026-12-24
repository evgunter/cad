# Coding of `A.md` and `B.md`

Judged from the two texts only. "S*n*" is the *n*th item of a review's style list, counted from the top. Style items carry no severity and no DEMONSTRATED / BY-INSPECTION label in either review, so they are given as "style" with the stated confidence.

## 1. The correspondence

| # | Defect or remark | A | B | Coding | Class |
|---|---|---|---|---|---|
| 1 | The merge refuses at the first unread ring although another loop is the certain outline | 1, MAJOR, DEMONSTRATED (likely) | 1, MINOR, DEMONSTRATED (sure) | BILATERAL | code |
| 2 | Loops with a point well past ε from every edge are refused; the PR's bound and count of the misses are false; DESIGN has no *Not yet* for it | 2, MINOR, DEMONSTRATED; also S7 in part | 2, MINOR, DEMONSTRATED | BILATERAL | code |
| 3 | Read or refused depends on the edge or corner a loop starts from | 3, MINOR, DEMONSTRATED | 3, MINOR, DEMONSTRATED (adds: the way it is run) | BILATERAL | code |
| 4 | The point beside an edge adds nothing that the area does not read; it is there for its order only | 4, MINOR, BY-INSPECTION, its cost DEMONSTRATED; also S1 | S4, style (likely) | BILATERAL | code |
| 5 | The `π·ε²` for each dropped edge is pinned by no row | 5, MINOR, DEMONSTRATED (mutant) | 6, first guard, MINOR, DEMONSTRATED (mutant) | BILATERAL | test-gap |
| 6 | Check 6 now calls a thin inverted loop a defect that the base passes | 6, MINOR, BY-INSPECTION; also claim 12 | claim 12 and Deviations, no severity, by reading and the PR's row | BILATERAL | code |
| 7 | The new refusal could not be raised from a public door | 9, NOTE, DEMONSTRATED; also claim 11 | claim 11, no severity, executed | BILATERAL | doc-or-claim |
| 8 | Refusal sentences do not name the two edges they speak of | S3 in part, style (likely) | 8, NOTE, BY-INSPECTION (adds: nor that the margin is their distance) | BILATERAL | code |
| 9 | Figures in the PR body have no committed row or instrument that takes them again | S8, style (likely) | S1, style (sure) | BILATERAL | doc-or-claim |
| 10 | The PR's own rows could not have shown row 2 | S6, style (likely) | S8, style (likely) | BILATERAL | test-gap |
| 11 | "The rule and no concession" holds only if edges may bend; by corners alone some small triangles are refused beyond the rule | 7, NOTE, BY-INSPECTION | none | UNILATERAL (A) | doc-or-claim |
| 12 | Two exact closures that the proof assumes (a skipped null edge; a curved edge's ends against the vertices) | 8, NOTE, BY-INSPECTION (unsure) | none | UNILATERAL (A) | code |
| 13 | Stale prose naming the old predicate | S2, style (sure) | none | UNILATERAL (A) | doc-or-claim |
| 14 | The refusal's subject is spelled four times and its ending comes three ways | S3 in part, style (likely) | none | UNILATERAL (A) | code |
| 15 | `gap_reading` reports a gap decided positive as rejected by a gate that passes on Zero | S4, style (likely) | none | UNILATERAL (A) | code |
| 16 | The attempts share state, though they read as independent tries | S5, style (likely) | none | UNILATERAL (A) | code |
| 17 | The premise failing in two of PR 10104's rows is disclosed and unscheduled | S7 in part, style (sure) | none | UNILATERAL (A) | process |
| 18 | The random row being evidence only is disclosed and unscheduled | S7 in part, style (sure) | none | UNILATERAL (A) | process |
| 19 | A public decision carries `EdgeKey`s of an intermediate body | S9, style (unsure) | none | UNILATERAL (A) | contract-API |
| 20 | The module header argues the converse at length, which decides nothing in the code | S10, style (unsure) | none | UNILATERAL (A) | doc-or-claim |
| 21 | A single closed edge is refused up to about 2.8 ε wide, against the module's stated bound | none | 4, MINOR, DEMONSTRATED | UNILATERAL (B) | code |
| 22 | An unread loop of splines costs about 70 times the straight-edge figure; the PR's table has no splines | none | 5, MINOR, DEMONSTRATED | UNILATERAL (B) | code |
| 23 | The disc's area in `turn_said` is pinned by no row | none | 6, second guard, MINOR, DEMONSTRATED (mutant) | UNILATERAL (B) | test-gap |
| 24 | `LOOKED` at 256 is pinned by no row | none | 6, third guard, MINOR, DEMONSTRATED (mutant) | UNILATERAL (B) | test-gap |
| 25 | Only the Boolean reads `crosses`; the other callers report a crossing loop as two near edges | none | 7, MINOR, BY-INSPECTION | UNILATERAL (B) | code |
| 26 | The converse's stated reason, that the region has no hole, fails once a bridge edge is dropped | none | 9, NOTE, BY-INSPECTION | UNILATERAL (B) | doc-or-claim |
| 27 | `beside` does not measure dropped edges, and the module does not say what the proof then needs | none | 10, NOTE, BY-INSPECTION | UNILATERAL (B) | doc-or-claim |
| 28 | DESIGN's area threshold omits the `π·ε²` for each dropped edge | none | 11, NOTE, no evidence label (sure) | UNILATERAL (B) | doc-or-claim |
| 29 | `crosses` is documented for one of the two cases that set it | none | S2, style (sure) | UNILATERAL (B) | doc-or-claim |
| 30 | About half of `turn.rs` is a search with ten or so tuned constants | none | S3, style (likely) | UNILATERAL (B) | code |
| 31 | `turn_said` compares with `2·ε²` where the disc's doubled area is `2π·ε²`, unexplained | none | S5, style (likely) | UNILATERAL (B) | doc-or-claim |
| 32 | The unread payload is hand-built in four places | none | S6, style (sure) | UNILATERAL (B) | code |
| 33 | Three helpers each sample a curve in their own loop | none | S7, style (unsure) | UNILATERAL (B) | code |

33 rows: 10 BILATERAL, 10 UNILATERAL (A), 13 UNILATERAL (B).

Judgements on whether two findings are one defect:

- **Row 4.** A's finding is that the attempt decides nothing that the area does not; B's style item is that removing it reddens nothing and that it is kept for its order. Taken as one. A's measured cost of a loop read off a point alone is a consequence that only A raises. A's S1 (the doc comment and header that say otherwise) is folded in, since A traces it to finding 4.
- **Row 6.** B reports the same change of answer, and codes it as held and as a better answer, not as a defect. It is mentioned, so the row is BILATERAL.
- **Row 7.** B's is a claims-list entry and not a finding. Same remark.
- **Row 8.** A speaks of the recourse that points at unnamed edges, B of the split's and section's sentences. Taken as one: the sentence does not name its edges. A's remark on the repeated spelling is split off as row 14.
- **Row 9.** A speaks of the cost and count tables, B of the one count of misses. Taken as one: the figures cannot be taken again from what is committed.
- **Row 10.** A names one row and B the random rows. Whether those are the same row cannot be told from the texts. Taken as one, since the remark is the same.
- **Row 12.** Two sites, kept as one row because A raises them as one assumption, that the chain closes exactly.
- **Rows 16 and 30.** Both criticise the shape of the search, and both would see it as one search. A's point is shared state and B's is tuned constants, and neither mentions the other's, so they are two rows.
- **Row 18 against row 10.** A's S7 says the random row's standing is unscheduled, which is not B's point about the shapes it draws. Kept apart.
- **Row 21 against row 2.** Both are refusals of loops with a deep point. B gives a separate mechanism (an edge's own far side is never seen) and a separate false bound, and A's shapes are all of several edges. Kept apart.
- **Row 22.** A's claim 14 says that it timed no spline edges. That is a gap in A's coverage and not a mention of the defect.
- **Row 26 against rows 11 and 20.** All three concern the converse, at different steps. Kept apart.
- **Row 27.** A's claim 1 considers dropped edges in the same proof and says they cancel wherever they move. It does not mention that a believed point may stand near one, or that the module is silent. Coded UNILATERAL (B), and this is the closest call in the table.

Remarks that stand only in a claims, executed or deviations list, with no numbered finding or style item in either review, have no row.

## 2. The tally candidates

none

The only MAJOR in either review is A's finding 1 (row 1), and it is BILATERAL.

## 3. Counts

By numbered finding:

| | A | A unilateral | of those DEMONSTRATED | B | B unilateral | of those DEMONSTRATED |
|---|---|---|---|---|---|---|
| MAJOR | 1 | 0 | 0 | 0 | 0 | 0 |
| MINOR | 5 | 0 | 0 | 7 | 3 whole (4, 5, 7), and 6 in part | 2 whole (4, 5), and 6 in part |
| NOTE | 3 | 2 (7, 8) | 0 | 4 | 3 (9, 10, 11) | 0 |

By table row, B's finding 6 is three rows, one BILATERAL and two UNILATERAL. B then has 9 MINOR rows, of which 5 are unilateral (21 to 25) and 4 of those are DEMONSTRATED (21 to 24). A's counts are the same by row as by finding.

Style items: A 10, B 8. They are outside these counts.

## 4. Severity divergence

- **Row 1**: A MAJOR, B MINOR. Each says that its rating turns on something open: A on reach from a document, B on whether any refusal that the base did not make counts as MAJOR.
- **Row 4**: A MINOR, B style item with no severity.
- **Row 6**: A MINOR (owes a ruling), B no severity (claim held as disclosed).
- **Row 7**: A NOTE, B no severity (claim not settled).
- **Row 8**: A style item with no severity, B NOTE.

Rows 2, 3 and 5 are MINOR in both. Rows 9 and 10 are style items in both.
