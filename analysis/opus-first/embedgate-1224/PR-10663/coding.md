# Blind coding, PR 10663, reports A and B

Read from the two reports and the protocol only; no claim was checked against code. Both reviews name head c18538663f and give APPROVE-WITH-FIXES.

## Findings table

| # | Finding | Claim | Severity in A | Severity in B | Basis in A | Basis in B | Coding |
|---|---|---|---|---|---|---|---|
| 1 | Ends check is empty at a cut (A1, B1) | Where a vertex rests inside an edge, both boundaries store that vertex's own point, so the check compares a point with itself. The new reading then certifies the in-plane pairs at any offset; the doc and body claim is false for partial ties, and no row covers a partial tie moved over the face. The gate still refuses. | MINOR | MINOR | Demonstrated (run, planted ties; same result with the check removed) | Demonstrated (run, stale ties; shorter and longer fillers) | bilateral |
| 2 | "Within ε of each other all along" is false (A2, B2) | The check is on stored vertices; each edge may stand a further pin off its own, so the bound is about 3 ε. Behaviour is within what the README allows; the function's doc and PR body need rewording. | MINOR | MINOR | Demonstrated (certified overlap 2.44 ε deep) | Demonstrated (certified overlap 2.15 ε deep) | bilateral |
| 3 | `departure`'s separator list is stale (A3, B3) | It calls itself the one place they are listed and says the arc pencil is last; the new reading runs after it and is not listed. | MINOR | MINOR | By inspection | By inspection | bilateral |
| 4 | Relation to PR 10264 (A4, B5) | Neither mechanism subsumes the other and they do not nest; the "one edge and its near ends" step (`parted_near_one`, `own`) is written twice and should be shared. | NOTE | NOTE | By inspection | By inspection (marked likely) | bilateral |
| 5 | False records in practice (A5; B "Records" under claims that held) | No Boolean-made or imported body was found with records false in the way the check guards. | NOTE | none given | Run for Booleans (marked likely); inspection for import | Basis not stated | bilateral, severity in A only |
| 6 | Cost (A6; B "Cost" under claims that held) | The new reading's cost is small. | NOTE | none given | Run | Run | bilateral, severity in A only |
| 7 | Straight corner, 180° (B4) | With both shared edges on one line and false records, an older reading certifies overlaps up to 1e5 ε, with the new reading on or off (predates the PR). The turns row says "at every turn" but skips 180. | not raised; see contradiction 1 | NOTE | none | Run for the certificates; inspection for the row, whose failure at 180 is only "likely" | B only |

Parts that differ inside bilateral findings:

- 1: B alone tried the shorter filler and gives a depth for the whole-body `Embedded` (about 1.6 ε at 2.5 ε).
- 3: B alone says the doc's "every piece as presented once" is stale. B puts the acute quadrant's hand-kept note in the finding; A has it under style. Both think that note's reasoning still holds.
- 5: B alone adds that `Built::recording` accepts any record, and that chained vertex ties can put valid ends up to 2 ε apart, where the check refuses.

### Style points with no severity (outside the counts)

| Point | In A | In B |
|---|---|---|
| `parted_at_its_vertex` and the new reading repeat one argument and its soundness text | Q1 | Q1 and the structure rating |
| Ends check sits inside `own`, whose comment does not mention it | Q7 | no |
| About 50 lines of doc for 65 of code; the vertex invariant is not in the type of `Boundary::vertices` | no | Q2 |
| One assertion in the bodies row checks two separate guards | no | Q3 |
| "The partner's zero is held to the same edge" needs `past_read` open beside it | no | Q5 |
| "Planes alone" is a stated limit with no tracker file | no (Q6: nothing found) | Q6 |
| `near.edges` is searched by key for an index the piece could carry | no | Q7 |

Style remarks that restate findings 1 to 4 are not listed again.

## Contradictions

1. **Straight corner with both edges shared (180°).** A, by inspection: `own` gets nothing there, "so the pair is refused". B, by running: the pair can certify through an older reading, with the new one on or off. They agree that the new reading does not certify it; they disagree on the pair's outcome. B's is the executed claim.

Apparent differences, not coded as contradictions:

- **Where `self_ties` drops the span.** For a longer filler, A says from 1.1 ε, B from 2.5 ε. B puts its 2.5 ε at about 1.6 ε at the notch's far vertex, so the two may measure the offset at different places. The reports do not settle it.
- **Later refusals in `departure_of`.** A says the certificate pre-empts them, harmlessly; B says it replaces only "not parted" answers. Both conclude the order is sound.
- **Deepest certified overlap with pins** (2.44 ε, 2.15 ε): two samples under the same 3 ε bound.
- **Cost figures** differ by build (A unoptimised, B opt 1).
- **The six breaks.** A saw one extra red row and puts it down to its own version of that break; B matched the body's table.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 3 |

Both executed probes, an oracle and the six breaks.

## Counts

| | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| A, as labelled | 0 | 3 | 3 | 6 |
| B, as labelled | 0 | 3 | 2 | 5 |
| Bilateral | 0 | 3 | 3 | 6 |
| A only | 0 | 0 | 0 | 0 |
| B only | 0 | 0 | 1 | 1 |
| Distinct | 0 | 3 | 4 | 7 |

- Two of the three bilateral NOTEs (5 and 6) carry a severity in A only; B reports the same conclusions as claims that held. If a finding must be labelled in both to be bilateral, the figures are 4 bilateral, 2 A only (NOTE), 1 B only (NOTE).
- Demonstrated MAJORs raised by one report only: none.
- Contradictions: 1.
