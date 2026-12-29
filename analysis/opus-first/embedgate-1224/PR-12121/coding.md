# Blind coding, PR 12121

## Findings table

Severities are each review's own. "Run" says whether that review demonstrated the finding by running something.

| Id | Finding | A | B | Class | Run in A | Run in B |
|---|---|---|---|---|---|---|
| F1 | The unread-end flag has no effect: `one_spread` returns `Unread`, every caller treats it as `Within`, `past`/`with_ends` drop it, and an edge with no `over()` sets no flag at all. | MINOR (A1) | MINOR (B4) | both | yes | yes |
| F2 | The PR body lists the mutant "an unread end refused" as killed, but it does not reproduce: the tests stay green. | MINOR (part of A1) | — | A only | yes | — |
| F3 | The `away` rule leaves out a vertex more than ε off the separator, though the ends there can still be over ε (up to 2 ε) past each other; the reason in the comment does not cover this, and the row's 1.2 ε case has an end 2.15 ε from its vertex, which no body has. | MINOR (A2) | NOTE (B5) | both | yes, at the reader; no body found | partly: attempts to plant it on a body were all refused by tier 3 |
| F4 | "Need not ask" at order two is argued wrongly: the ends' share is `√(2·depth·κ)`, beside the depth and in no sum, so the text should give its size and say "not summed". | MINOR (A3) | — | A only | no (inspection, arithmetic) | — |
| F5 | The stored vertex does enter one sum, through `f0` in `beside_into_corner`, against the body's and README's text. | MINOR (A4) | — | A only | no | — |
| F6 | The table of arms that sign a corner is incomplete: it omits `flat_walls_part`, and the body's table omits `one_spread`'s early return where a zero has no value (B adds `joint_box`). | MINOR (A5) | NOTE (B6) | both | no | no |
| F7 | Pairs that some plane holds within ε are now refused, because the one plane read is not the least one. | NOTE (A6) | MINOR (B3) | both | yes | yes |
| F8 | "Read once for a pair of cells" is false: `EdgeEnds` is built per piece pair, per separator and again in `slipped_apart`. | NOTE (A7) | — | A only | no | — |
| F9 | A pair certified in pieces, each under its own plane, can be past ε in every single direction (1.01 to 1.21 ε), and the README does not say the distance is held per piece pair. | — | MINOR (B1) | B only | — | yes, on hand-built faces |
| F10 | "1.9 ε past each other" overstates the slab fixture: the least overlap is 1.40 to 1.89 ε. | — | MINOR (B2) | B only | — | no run stated: computed from the fixture's geometry |

Coding choices:
- F2 is split from A1 because it is a separate defect (a claim in the PR body) that B does not raise. Unsplit, A has 7 findings and A only is 3.
- B7, B8 and B9 are numbered NOTEs that only confirm claims. They are 3 confirmations, not findings. A numbers no confirmation; it lists its own under "Claims that held".
- protocol.md does not say to code style answers as findings, so none is. For information, both reviews put the same point first under Q1: `edge_ends` duplicates the closure in `ends_apart`.
- Unnumbered remarks in either review are not coded.

## Contradictions

1. **Whether the head certifies a pair past ε.**
   - A: "I found no certified pair past ε"; its two-plane-corner oracle gives 0 of 2,400 on the head.
   - B: 4 of its 1,811 certified hand-built wedge pairs are past ε, "worst 1.21 ε" (F9).
   - The samples differ, so both results can be true. On bodies the two agree: neither found one.
2. **Order two (partial).**
   - A: "'need not ask' at order two is argued wrongly" (F4).
   - B: "Order two holds" (B7, "Likely; by inspection, not planted").
   - They agree that the share is beside the sum and small at ordinary sizes, and A lets the code stay. They differ on whether anything needs correcting. A's sizes are at ε 1e-6 and B's at 1e-9.

Differences in certainty, not contradictions:
- F3: A could not close the case of a plane chosen for a spline edge. B says "every other separator I read holds its shared vertex within ε".
- F1: A is unsure whether a built body can have an edge with no `over()`. B says "by inspection that is only null scaffolding".

The mutant tables give different counts of red rows, but B's is out of the 10 rows it ran and A does not state its set, so this is not coded as a contradiction.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 3 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 4 |

## Counts

Distinct findings: 10. No MAJOR in either review.

| Class | Total | MINOR | NOTE |
|---|---|---|---|
| both | 4 (F1, F3, F6, F7) | A 3, B 2 | A 1, B 2 |
| A only | 4 (F2, F4, F5, F8) | 3 | 1 |
| B only | 2 (F9, F10) | 2 | 0 |

Of the 4 in both, one has the same severity (F1, MINOR). A is higher on F3 and F6, B on F7.

| Review | Findings | MINOR | NOTE | Demonstrated by a run | Numbered confirmations |
|---|---|---|---|---|---|
| A | 8 (7 as numbered) | 6 (5 as numbered) | 2 | 4 of 8: F1, F2, F3, F7 (3 of 7 as numbered) | 0 |
| B | 6 | 4 | 2 | 3 of 6: F1, F7, F9 | 3 |

Not counted as demonstrated for B: F3 (its runs planted no failure) and F10 (computed, no run stated).
