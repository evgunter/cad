# Blind coding, PR 12159

Basis: protocol.md does not itself hold the coding rules; it points to `docs/DUAL-REVIEW-PROTOCOL.md` (rules 6 and 7), which was outside the permitted files. This coding follows the brief: each review's own severities, and a match only for the same defect at the same place. protocol.md does not say that style answers are findings, so Q1 to Q8 are not coded. A numbered finding that holds several separable defects is split; each part keeps its parent's severity.

## Findings table

| Id | Finding | Severity in A | Severity in B | Class |
|---|---|---|---|---|
| F1 | A disc touching a rim made of two smoothly joined arcs, certified on base, is now refused (`rim_off`, `injective.rs:27360`); the PR body and a tracker line say or imply otherwise. | — | MAJOR (MAJOR 1) | B only |
| F2 | The separating surface runs along one edge's own ray, not between the two, so offset or heading error is overcharged and pairs within ε that base certified are lost. | MINOR (MINOR 1) | MINOR (MINOR 2) | both |
| F3 | Some wide cells (about 0.3 of the radius and up) with exact circles certify on base and not here; smaller cells recover. | MINOR (part of MINOR 1) | NOTE (NOTE 6) | both |
| F4 | `two_rims_that_touch_are_parted…` claims red if the sides are not asked to be opposite; that mutant stays green. | MINOR (MINOR 2) | MINOR (part of MINOR 3) | both |
| F5 | The same row's "rim used twice" case does not exercise its guard: without `uses.len() != 1` (`:27365`) it stays green. | MINOR (part of MINOR 2) | — | A only |
| F6 | The same row claims red if an edge at the vertex is not asked about; that mutant stays green, so `rim_off`'s edge guard is pinned by no row. | — | MINOR (part of MINOR 3) | B only |
| F7 | `the_surfaces_between_two_rims_are_one_list_either_face_first` (`:46458`) claims red if the list is read off the face asked first; it stays green without the key ordering. | — | MINOR (part of MINOR 3) | B only |
| F8 | The row at `:45866` claims red if the vertex is not asked to be tied; dropping `tied_at` stays green. | — | MINOR (part of MINOR 3) | B only |
| F9 | The body's "6 to 7 % more splits" does not describe the change from base. | NOTE (NOTE 4) | MINOR (MINOR 4) | both |
| F10 | Stale "a rim's cylinder" prose at `injective.rs:462` and `tied_vertex/across_rows.rs:1726`. | MINOR (MINOR 3) | NOTE (NOTE 5) | both |

Confirmation, counted apart: A's NOTE 5 ("the pair refuses as before" is right for a corner or a run-on at the vertex). B has no numbered confirmation.

Judgement calls:
- **F2**: same mechanism and same loss. A gives the cause as "likely" and stresses shared offsets and headings; B demonstrates it on `rims_parted` alone and stresses relative heading. A also faults the body for not disclosing the loss; B faults the comment at `:46355`.
- **F5 and F6** are kept apart: same row and function, different guard mutants. A lists "a third edge admitted at the vertex" as a mutant it did not try. If they were merged, the counts would be 6 both, 0 A only, 3 B only.
- **F9**: same sentence, different diagnosis. A says the change is not uniform (−16 % to +50 %); B says the figure is stale and has the wrong sign.

## Contradictions

No point is flatly denied. Three are in tension:

1. **"The pair refuses as before."** A, NOTE 5: "is right for a corner or a run-on at the vertex … I expected a regression there and found none." B, MAJOR 1: "This shape is not listed, and it did not refuse before." The shapes tried differ: A's run-on was an arc into a line; B's was an arc into an arc.
2. **What the fixes need.** A: "no kernel change is needed." B: "Either read the shape again, or state the loss and file it." B's second option also needs no kernel change; the verdicts differ.
3. **The edge at the vertex in the rows.** A, section 9: "The third edge at the vertex is still asked." B, MINOR 3: "`rim_off`'s edge guard … is pinned by no row." A case may be present without pinning the guard, and A did not try that mutant.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 4 | 3 |
| Verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |

## Counts

Distinct findings: 10 (5 both, 1 A only, 4 B only).

| Class | Count | Severities |
|---|---|---|
| both | 5 | MINOR in both: 2 (F2, F4). A MINOR, B NOTE: 2 (F3, F10). A NOTE, B MINOR: 1 (F9) |
| A only | 1 | MINOR 1 (F5) |
| B only | 4 | MAJOR 1 (F1), MINOR 3 (F6, F7, F8) |

| Review | Coded findings | MAJOR | MINOR | NOTE | Demonstrated by a run |
|---|---|---|---|---|---|
| A | 6 | 0 | 5 | 1 | 5 (all but F10) |
| B | 9 | 1 | 6 | 2 | 8 (all but F10) |

As each review numbers them:

| Review | Findings | MAJOR | MINOR | NOTE | Demonstrated | Confirmations |
|---|---|---|---|---|---|---|
| A | 4 | 0 | 3 | 1 | 3 | 1 (NOTE 5, demonstrated) |
| B | 6 | 1 | 3 | 2 | 5 | 0 |
