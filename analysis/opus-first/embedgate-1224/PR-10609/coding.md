# Blind coding, A against B

Unit of coding: a reviewer's numbered finding, at that reviewer's own grade. Partial overlaps are coded once and the remainder noted. Style items carry no grade, so they are tabled and counted apart. DEM = demonstrated, INS = by inspection, as the reviewer says.

## Findings table

| # | Finding | A | B | Coding |
|---|---|---|---|---|
| 1 | The "tangent from inside" sign guard holds only for a plane; two nested cylinders are certified by the other order, and the `touch_clears` doc does not say so | MINOR (A1, DEM) | NOTE (B9, DEM on cells) | BILATERAL, grades differ |
| 2 | Refusal kinds misname the reading: `touch_line_at_rest` maps every error, in-band ones included, to `FaceFaceNotOneTouch` | MINOR (A2, INS) | MINOR (B5, DEM) | BILATERAL on this core. A alone adds: any sphere is `FaceFacePoint` against the tracker row, and `Apart`/`NotTangent` go to `FaceFaceCurvedLocus`. B alone adds: `touch_of` discards its escalation |
| 3 | `Along::Touch` carries no identity, so the `strange` exemption can apply across different touch lines | NOTE (A6, INS) | NOTE (B8, INS) | BILATERAL. A alone adds: horns and apex lobes unchecked in `cut_at_touches` |
| 4 | Paths with no row: end at a vertex, `FaceFacePoint`, two stretches or a hole, `to_far` failing | MINOR (A3, DEM for the vertex mutant) | none | A-only |
| 5 | "Never offered to the search" is guarded only by a slow row outside the default filter | MINOR (A4, DEM) | none (B holds the claim itself by inspection) | A-only |
| 6 | An ordinary shared vertex counts as a named end; unstated, no row | NOTE (A5, INS) | none | A-only |
| 7 | The tracker row's earlier spec was replaced without disclosure | NOTE (A7) | none | A-only |
| 8 | The link trusts one stored surface entirely | NOTE (A8, DEM) | none | A-only |
| 9 | A flush end between two undersides refuses even on one stored surface (`EmbeddingUncertified`); the tracker row misdiagnoses it and the headline needs the exception | none | MINOR (B1, DEM) | B-only |
| 10 | The row's fixture `stand` is called valid but refuses `SolidOuterShells` | none | MINOR (B2, DEM) | B-only |
| 11 | No row guards the slope term in `touch_clears`; the mutant survives | none | MINOR (B3, DEM) | B-only |
| 12 | The new refusal names are often masked by an earlier refusal, against the README and PR body | none | MINOR (B4, DEM) | B-only |
| 13 | `a_sheet_through_the_line_refuses` does not go red as documented | none | MINOR (B6, DEM) | B-only |
| 14 | "Costs nothing I can measure" is false for close bores (up to 488 s) | none | NOTE (B7, DEM) | B-only |
| 15 | Stale tracker text at `:37` on dividing cells by side of the line | none | NOTE (B10, INS) | B-only |

Near misses kept apart: 4 and 12 both concern "each refuses by its own name", but A says it is unpinned and B says it is untrue. A's style item on stale text at `:66` of the same tracker file as 15 is a different sentence.

Ungraded style items:

| Item | A | B | Coding |
|---|---|---|---|
| `CertificateArm::SecondOrder` with `SharedCell::Face` borrows a name that does not fit | Q7 | Q5 | BILATERAL |
| The `faces` vector is kept parallel to the sectors by hand | in its idiom rating | Q7 | BILATERAL |
| One pose written three times | Q1 | none | A-only |
| `touch.at` mapped in two copied loops | Q1 | none | A-only |
| `touch_clears` doc longer than its code | Q2 | none | A-only |
| The "either way round" assertion can hardly fail | Q3 | none | A-only |
| Stale tracker text at `:66` | Q4 | none | A-only |
| A line ending inside a face has no tracker row | Q6 | none | A-only |
| `touch_of` takes the first point within ε, unlike `one_overlap` | none | Q1 | B-only |
| The "no other meeting" premise is unmarked | none | Q2/Q4 | B-only |
| README paragraph not reflowed | none | Q8 | B-only |

A's Q5 repeats its finding 2 and A's Q7 on `Along::Touch` repeats its finding 6; neither is counted again.

## Contradictions

1. **The cut at a held ray.** A lists the mutant "cut at a held ray" as red on a row. B reports that allowing a cut at a ray inside another sector leaves every row green, and only the bound case is guarded. Both can be true if A's mutant removed both cases; the reports do not settle it.
2. **The flush end.** A calls the limit "disclosed and scheduled". B ran the body and says the disclosure understates the limit and the tracker row names the wrong cause.
3. **What backs nested cylinders.** A says sidedness "rests on that confirm alone", by inspection. B says it rests on the confirm and the link, and saw the link refuse both ends.

No contradiction on the verdict, on soundness (neither found overlap past ε certified) or on the sink and tilt splits, which agree where both tested.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom / structure | 3 | 4 |
| Test quality | 3 | 4 |
| Doc / comment honesty | 3 | 3 |
| Executed or read only | executed (oracle, bodies, mutants) | executed (oracles, bodies, mutants) |

## Counts

Numbered findings:

- Distinct findings: 15
- Bilateral: 3 (rows 1, 2, 3)
- A-only: 5 (2 MINOR, 3 NOTE)
- B-only: 7 (5 MINOR, 2 NOTE)

| Reviewer | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| A | 0 | 4 | 4 | 8 |
| B | 0 | 6 | 4 | 10 |

Demonstrated MAJORs raised by one reviewer only: none.

Ungraded style items, not in the counts above: 11 distinct, 2 bilateral, 6 A-only, 3 B-only.
