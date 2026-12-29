# Blind coding, PR 12077

Coding basis: protocol.md names both/unilateral coding and severities but refers the detailed rule to a document outside these three files. It does not say style answers are findings, so Q1 to Q8 answers are not coded. Neither are remarks made only under "claims" or "what held"; where one touches the other review's finding, the row says so. A numbered finding with separable parts is split only where the reviews' parts do not line up (A MINOR 4, B MINOR 1).

## Findings table

| Id | Finding | Severity in A | Severity in B | Class |
|---|---|---|---|---|
| F1 | The PR cures an open tracker row (seam cut in two) without saying so, and makes a second row (turned seam's pieces) partly untrue. | MINOR (1), run | — | A only |
| F2 | The new P1 row's stated cause, "That pair is grown and not parted", is wrong: the pair is never asked of `strip`. | MINOR (2), run | — (B NOTE 7 says it did not trace the cause) | A only |
| F3 | The crossing row `two_walls_that_cross_beside_the_turn_are_never_parted` stays green when the sign is read along the strut alone. | MINOR (3), run | — (B lists this mutant as not run) | A only |
| F4 | The condition "each edge runs on from it" in `one_spline` is pinned by no row. | MINOR (4, first part), run | MINOR (2), run | both |
| F5 | The `on_edges` guard in `seam_of` is pinned by no row. | MINOR (4, second part), run | MINOR (1, first part), run | both |
| F6 | Two more guards in `seam_of`, `one_side_edge(..).is_none()` and the test that a side's edges are among the two, are pinned by no row. | — (claim 9 and style Q7 note the first stays green, not raised as a finding) | MINOR (1, other parts), run | B only |
| F7 | `one_spline` accepts two equal wide brackets as one meeting parameter, looser than the doc's "both spans hold one parameter". | NOTE (6), no run stated | MINOR (3), run | both |
| F8 | The lead sentence of `graphs_of` is stale: it still says "of two that are arcs of one circle". | NOTE (5), inspection | — | A only |
| F9 | Some valid bodies still refuse by spending the pair budget (near-touching darts, circle phase -0.01), and a bent dart at `Interval` does not build. | NOTE (7), run | — | A only |
| F10 | A closed spline cut in two is taken, and the doc is silent on it. | — (claim 1 notes it is taken and safe, not raised as a finding) | NOTE (4), run for the answer | B only |
| F11 | The doc's argument for V, that one wall leaves the graph one way all through the turn, is not what the code's soundness relies on. | — (claim 4 and style Q2 make a like remark, not raised as a finding) | NOTE (5), inspection with rows run | B only |
| F12 | Two existing sweep rows move to the nightly set and the PR body does not say so. | — | NOTE (6), inspection | B only |
| F13 | The P1 row's refusals reproduce, but it omits that at ε 1e-6 all three spend the pair budget, and its split counts differ from those measured at head. | — | NOTE (7), run | B only |

## Contradictions

One direct contradiction, in the style answers:

- **Q4.** A: "Q4, matters most, sure. MINOR 1 is probably a class", pointing to further stale rows. B: "Q4, Q6, Q8 exercised: nothing found."

Tensions, where the statements can both be true:

- **The crossing row.** A: it "does not reach the sign" (MINOR 3, Ratings). B: "The positive rows and the cross row's control are good". B did not run A's mutant.
- **The P1 row.** A: "The rest of the row holds." B: "My receipts read 8,112 and 12,450 splits against the row's 5,592 and 10,240". A does not mention the split counts.
- **A crossing body.** A: "A loft whose walls pass through each other is still `Crosses`." B: "No refusing body made ... so 'must refuse' rests on the unit rows alone." B speaks of its own lofts.
- **Darts.** A: "16 dart variants are embedded at all three ε". B: "a dart to 0.001 at 1e-6 ... spends the budget both ways". Whether that dart is among A's 16 is not stated.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 4 | 4 |

## Counts

Distinct findings (13 rows):

| Severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 2 (F4, F5) | 3 (F1, F2, F3) | 1 (F6) |
| MINOR in B, NOTE in A | 1 (F7) | n/a | n/a |
| NOTE | 0 | 2 (F8, F9) | 4 (F10 to F13) |
| Total | 3 | 5 | 5 |

By each review's own numbering: A has 0 MAJOR, 4 MINOR, 3 NOTE; B has 0 MAJOR, 3 MINOR, 4 NOTE.

Demonstrated by a run:

- **A: 5 of 7** as numbered (1, 2, 3, 4, 7); 6 of its 8 rows here. NOTE 5 is by inspection. NOTE 6 is "sure on behaviour" with no run stated, so it is not counted.
- **B: 5 of 7** as numbered (1, 2, 3, 4, 7); 6 of its 8 rows here. NOTE 4 is run for the answer only. NOTES 5 and 6 are marked inspection.
