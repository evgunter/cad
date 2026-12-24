# Blind coding of A and B

Coded from the two reports and protocol.md only. The detailed tally criteria (rule 6 of `docs/DUAL-REVIEW-PROTOCOL.md`) were not among the files, so "shared" here means: the same defect at the same place, whatever each review's label. No finding was checked against the code.

"dem." = demonstrated by a run; "insp." = by inspection. "Style" = raised only in that review's style section, with no severity label. Numbered findings that bundle several defects are split.

## Findings table

| # | Finding | A | B | Shared |
|---|---|---|---|---|
| 1 | `departure`'s list of separators omits `halves_part`. A adds two older omissions, `cut_apart` and the per-piece carrier reading | MINOR 1, insp. | MINOR 1, insp. | yes |
| 2 | `held_to_facts`' doc on `toward` is stale against what `halves_part` passes. A adds `Tangent::toward`'s doc | MINOR 2, insp. | MINOR 2, insp. | yes |
| 3 | The "What is lost" bound on the moved corner holds for the bisector only, not any ray | MINOR 2, insp. | - | A only |
| 4 | `As::Over`'s doc still names `across_the_line` as its only user | Style, sure | MINOR 2, insp. | yes, severity differs |
| 5 | No row pins the column as the cut: with the bisector both rows stay green | MINOR 3, dem. | MINOR 4, dem. | yes |
| 6 | No row has two faces that cross; the tracker's bent-rim refusal is not built | MINOR 4, insp. | - | A only |
| 7 | The `parts` conjunct in `halves_part` has no row guarding it | NOTE 5, dem. | NOTE 5, dem. | yes |
| 8 | The strip's moved corner for a given ray has no row guarding it | NOTE 5, dem. | - | A only |
| 9 | The shape the tracker row reported (disc cut at the vertex's row) has no row | NOTE 6, insp. | - | A only |
| 10 | A tracker row cites the PR's branch name as if it were a row | NOTE 7, insp. | - | A only |
| 11 | Cost: about 35% longer on probe cells with the arm on | NOTE 8, dem. | - | A only |
| 12 | The reason given for trying both axes is the rarer one | - | MINOR 3, dem. | B only |
| 13 | The column may be unnecessary: the bisector and existing presentation might do | Style, likely, dem. ("matters most") | - (see Contradictions) | A only |
| 14 | The `tangent_at` / `parts` / `held_to_facts` chain is repeated, three copies in all | Style, sure | Style, likely ("most important") | yes |
| 15 | `halves_part`'s doc: long, a paragraph repeats the bullets, the bend over both edges is underplayed | Style, sure | Style | yes |
| 16 | `[by, by]` passes one direction twice. B adds that `ray_between`'s doc covers only one of its two jobs | Style, sure | Style, sure | yes |
| 17 | The "On a plane alone" comment is misplaced | Style, sure | - | A only |
| 18 | The `Map::Chart` test cannot fail | Style, likely | Style, likely | yes |
| 19 | Over-long doc line at `:49867`. B adds `:26898` | Style, sure | Style, sure | yes |
| 20 | A tracker row filed closed holds measurements that belong to the open TANG row | - | Style, likely | B only |
| 21 | The first row's test is about 140 lines with a one-paragraph doc | - | Style, unsure | B only |

Not counted, because they report no defect:
- The body's mutants go red as listed: B's NOTE 6, A's claim 8.
- Claim 2 holds more strongly than the doc says: both.
- Both arcs' ends 0.9 epsilon along their arcs refuse a valid pair, a loss the doc admits: B's claim 4.

## Contradictions

No direct contradiction on soundness: both report no wrong certificate and hold every claim they were given.

1. **Whether the bisector removes the need for both axes (unresolved, checkable by a run).** A's item 13 suggests the bisector could replace the column and drop the axis loop, with 425 of 437 newly certified pairs kept using `present_cut_corner` as it stands. B's MINOR 3 ran the bisector with one axis only: the rows still go red, and in 204 of 209 one-axis failures the bisector failed too. The runs may differ in how the axis is chosen; the reports do not say.
2. **Why a column can fail (emphasis).** A repeats the doc's reason, a column near the tangent, without questioning it. B says that reason accounts for only 5 of the 209 failures.

Differences of weight, not of fact:
- The bisector loses 12 of 437 pairs in A and 6 of 414 in B. A reads this as the column perhaps not being needed, B as "the choice does matter".
- A faults the rows for having no crossing pair; B calls the refusal cases strong.
- Item 4 is a style remark in A and part of a MINOR in B.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |
| Executed anything | yes: 30,000-pair oracle, mutants | yes: about 6,500-pair oracle, mutants |

## Counts

As each review numbered them:

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 0 | 4 | 4 |
| B | 0 | 4 | 2 (one is a confirmation) |

Distinct findings after splitting and merging: **21**. A has 18, B has 13.

| | Total | MAJOR | MINOR | NOTE | Style only | Demonstrated |
|---|---|---|---|---|---|---|
| Shared | 10 | 0 | 4 (1, 2, 4, 5) | 1 (7) | 5 (14, 15, 16, 18, 19) | 2 (5, 7) |
| A only | 8 | 0 | 2 (3, 6) | 4 (8, 9, 10, 11) | 2 (13, 17) | 3 (8, 11, 13) |
| B only | 3 | 0 | 1 (12) | 0 | 2 (20, 21) | 1 (12) |

Shared findings are placed at the higher of the two labels; only item 4 differs. Demonstrated MAJORs raised by one review only: 0 each way.
