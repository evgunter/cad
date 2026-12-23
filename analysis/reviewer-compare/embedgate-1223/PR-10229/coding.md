# PR 10229: blinded correspondence coding

Sources: the protocol (rules 5 to 7), A.md and B.md only. No claim was checked against the code.
Verdicts: A NOT-MERGEABLE-AS-IS; B APPROVE-WITH-FIXES.

DEM = DEMONSTRATED (run); INSP = BY-INSPECTION. "Unrated" = the report states the behaviour under a claim, without a severity.

## 1. Findings

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | Merged with current main, `topo` does not compile (E0599, `run.lo()`); the census file is a modify/delete conflict | MAJOR (1) | not raised | DEM | - | UNILATERAL A |
| 2 | The folded-walls row cannot fail: `facts: None` refuses before any presentation | MINOR (2) | MINOR (2) | DEM | DEM | BILATERAL |
| 3 | The `wraps` guard is load-bearing and has no row; the comment and body call it an unreached defence | MINOR (3) | not raised (calls it a real defence) | DEM | - | UNILATERAL A |
| 4 | Docs that enumerate the corner readings went stale (`unread_corners`, `straight_angle`, module depth concession; B adds `leaves_line`, `curved_walls`, the module's list) | MINOR (4), and style Q4 | style, "matters most" (S1) | INSP | INSP | BILATERAL |
| 5 | `on_vertex`: the new caller's rectangle need not contain `V`, and the bound's argument does not say so | MINOR (4, last bullet) | not raised | INSP | - | UNILATERAL A |
| 6 | An undecided corner of this shape goes from `Structural` to `Local` down to the depth floor; cost undisclosed | MINOR (5), and style Q6 | NOTE (8) | DEM for the type change; cost "likely" | INSP | BILATERAL |
| 7 | No row guards asking the walls over `R` as well as over the cell | NOTE (6) | not raised | DEM | - | UNILATERAL A |
| 8 | Dropping the `toward` filter leaves every row green | NOTE (6) | NOTE (4) | DEM | DEM | BILATERAL |
| 9 | "A rounding short of the turn" is not always read (linear rim from 0 to just below 2π is `Local`) | NOTE (7) | not raised | DEM | - | UNILATERAL A |
| 10 | The presentation carries `corner: false` though it reads through a vertex | NOTE (8) | not raised | INSP | - | UNILATERAL A |
| 11 | Start gap and dip are not summed, so together they reach nearly 2 ε | unrated caveat (claim 4) | NOTE (6) | DEM | DEM | BILATERAL |
| 12 | The reading decides the wall's side at order two without reading a tier-3 tie, against the README/DESIGN clauses | not raised | MINOR, "blocker if the clause binds" (1) | - | certificate DEM; clause reading INSP | UNILATERAL B |
| 13 | `closed(r)` is load-bearing and no row guards it; without it an open 0.6-turn arc is presented | not raised | MINOR (3) | - | DEM | UNILATERAL B |
| 14 | Four more conditions stay green when broken: `Map::Chart`, `walls.len() > 1`, keeping `V` in the lone reading, `at == v` | not raised | NOTE (4) | - | DEM | UNILATERAL B |
| 15 | `closed_line_at` accepts a two-turn image and an arc just over half a turn (the latter refused later by cover) | unrated, as "holds" (claim 2) | NOTE (5) | DEM | DEM | BILATERAL |
| 16 | The held axis is never asked, so a closed "ruling" longer than π passes: half a turn compared with metres | not raised | NOTE (5) | - | DEM | UNILATERAL B |
| 17 | A sub-ε dip (0.3 ε) with a decided point slope is typed `Structural` | not raised (says only that it is refused) | NOTE (6) | - | DEM | UNILATERAL B |
| 18 | A wall used twice is dropped as a seam before the reading sees it, even if it falls across the rim | unrated, "as elsewhere" (claim 1) | NOTE (7) | not stated; coded INSP | DEM | BILATERAL |
| 19 | Three fast-set rows are red on the head and on `origin/main` | not raised (reports the set as passed) | NOTE (9) | - | DEM | UNILATERAL B |
| 20 | STYLE: `present_closed_line` re-writes `present_line_corner`'s placing and part of `beside_line` | style, "matters most" (Q1) | style, "matters" (S2) | INSP | INSP | BILATERAL |
| 21 | STYLE: the new copy does not ask `chart_regular`, which the line corner's does | not raised | style (S2) | - | INSP | UNILATERAL B |
| 22 | STYLE: "either way" is got by calling `leaves_line` twice with an invented direction | style (Q7) | style (S3, idiom rating) | INSP | INSP | BILATERAL |
| 23 | STYLE: the "no other vertex in the cell" premise is tested by the caller, not the function that needs it | style, unsure (Q7) | style (idiom rating) | INSP | INSP | BILATERAL |
| 24 | STYLE: about half as many lines of argument as of code in `present_closed_line` | style, unsure (Q2) | style, likely (S4) | INSP | INSP | BILATERAL |
| 25 | STYLE: the cylinder-only scope has no (tracker) row | not raised | style, unsure (S5) | - | INSP | UNILATERAL B |
| 26 | STYLE: the slope row carries an orchestrator "Ruling", a design choice in a tracker file | not raised | style, unsure (S5) | - | INSP | UNILATERAL B |
| 27 | STYLE: the body table has no register | not raised | style, unsure (S6) | - | INSP | UNILATERAL B |
| 28 | STYLE: no row runs the reading to a certificate or runs a pinched body | not raised | style, unsure (S6, test rating) | - | INSP | UNILATERAL B |

Judgement calls:
- Rows 11, 15 and 18 are bilateral because A mentions the behaviour, though not as a defect. If only a raised defect counts, 15 and 18 become unilateral to B (11 is a stated caveat and stays).
- Row 17 is unilateral because A never mentions how the refusal is typed, which is B's point.
- Row 14 is one row for one class (unguarded conditions); counted singly it would be four.
- Row 25 reads B's "row" as a tracker row, from its Q6 label.
- B's S4 remark on the old guard's reason is joined to row 12.

## 2. Counts

| | Total | Bilateral | Unilateral A | Unilateral B |
|---|---|---|---|---|
| Non-style | 19 | 7 | 6 | 6 |
| Style | 9 | 4 | 0 | 5 |
| **All** | **28** | **11** | **6** | **11** |
| MAJOR | 1 | 0 | 1 (row 1) | 0 |

B raised no MAJOR. Row 12 is a MINOR that B says blocks if the clause binds.

## 3. Divergences and contradictions

Severity divergences on bilateral findings:
- Row 4: A MINOR, B style.
- Row 6: A MINOR, B NOTE.
- Rows 11, 15, 18: A unrated, B NOTE.

Contradictions:
- **`wraps` (row 3).** B: "Both second guards are real: the `wraps` mutant is green", and finding 4 treats it as properly marked defence. A ran short-arm cells about a turn wide, where this guard alone refused 12,816. B's evidence is only that the eight rows stay green, which A's finding explains.
- **Fast set (row 19).** A: "Topo's fast set at the head: 5,893 passed, as the body says." B: three named rows are red on the head, and 5,893 "was at an earlier merge". B also gives a set size of 5,134, which does not fit 5,893, and its run was incomplete (4,212) when sent. Unresolved from the reports.
- **Tracker coverage (row 25).** A: "what is left unread has tracker rows". B: the cylinder-only scope has none.

Weaker tensions:
- Claim 4: A "holds, with a caveat"; B "holds in size only", because of the tie (row 12). A never mentions ties.
- The filed slope case: A says it is now `Local`; B calls that subject `Structural` (row 17), while its finding 8 says a slope missing zero is now `Local`. They may be describing different stages.
- The bases differ: A names merge base `2aea531bc4`, B base `a5138760ab`. The head is the same.

## 4. Tally candidates

**One: row 1 (A), the merged tree does not compile.**
- (a) Unilateral and MAJOR: met.
- (b) Class code: met. The census conflict alone would not carry it.
- (c) One defect: met.
- (d) Demonstrated: met, by a failing `cargo check`.
- (e) Fair pair: cannot be settled from the reports. Neither says it was interrupted; B sent with its fast set unfinished.

For the adjudicator: the defect is in the merge with a later main, not in the frozen head itself. Whether that counts as a defect of the reviewed change is not settled by rule 6.

Not candidates: row 12 was raised as MINOR, so it fails (a), and its clause reading is by inspection. Rows 3 and 13 are demonstrated but MINOR.
