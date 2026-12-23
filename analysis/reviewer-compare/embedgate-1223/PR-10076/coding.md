# Correspondence coding: reports A and B, head 32dcdd02e8c

Coded blind under rules 6 and 7. Both verdicts are APPROVE-WITH-FIXES and both say no wrong certificate was found. Neither report raises a MAJOR.

`Dem.` = demonstrated by execution; `insp.` = by inspection. Style items carry no ladder severity and are marked `style`. Composite findings are split where their parts are separate defects; duplicates within a report are merged. `inj` = `crates/topo/src/injective.rs`.

## Bilateral

| # | Finding | A | B | Evidence | Class | Divergence |
|---|---|---|---|---|---|---|
| 1 | The reach's span branch (`inj:8004-8007`) is unpinned: always reading the cell's own span leaves every row green, so the row doc's "red, vacuous, if…" (`inj:28337-28339`) is false | MINOR 3, sure | MINOR 1 and S4, sure (S4 unsure) | Dem. both | test-gap / doc | No severity divergence. A adds that the branch buys completeness, not soundness, and that the comment at `inj:7995-8004` misstates it; its mutant did change some reads (more `Local`). B's mutant changed nothing in its probe, and B suggests dropping the branch. |
| 2 | The `rise > 0` guard in `BesideApex::curves` (`inj:21832-21833`) is unpinned: `\|rise\|` survives | MINOR 2 (second bullet), sure | NOTE 9, likely | Dem. both | test-gap | **Severity: MINOR against NOTE.** A treats it as part of an unpinned margin. B argues the clamp makes κ 0, so the guard only decides whether a `Curves` exists for `(Clear, Curves)`. |
| 3 | The open tracker row `three-refusal-sites-of-the-embedding-ask…md:60-80` is now false about `singular_ends`' sheet arm | MINOR 5, sure | MINOR 3, sure | insp. both | doc | None |
| 4 | The test door's panic is warranted: bypassed, a cap turned about the axis reads `Embedded` | NOTE 7 (last sentence), sure or unsure not separable (header says unsure) | NOTE 7, sure | Dem. both (A's header says inspection, but this part was run) | test support, confirmation | None in fact (A turned ±1e-6, B 0.01). B draws the further conclusion that must-refuse evidence can only sit at `sign_on`. |
| 5 | `BesideApex` re-derives the spindle chart in topo beside geom's own jets | style Q1, "matters most", sure (also in the idiom rating) | S2, marked, likely (also in the idiom rating) | insp. both | style | Emphasis: A names `Surface::jet_along` as the thing duplicated; B's concern is that one row alone holds the two conventions together. |
| 6 | What the cusp-only reading concedes for a leaned plane: held within ε in depth, but accepted along the axis | NOTE 6, sure | NOTE 8, unsure | A dem.; B insp. plus runs | contract / doc | **Fact or reading:** A says this follows DESIGN's order-two (depth) rule and wants a sentence of doc. B says `A` is decided over the cell and "not as DESIGN's depth", and leaves conformity open. A alone measures the reach (up to 3e5 ε and 1.8e11 ε). |
| 7 | `BesideApex`'s doc is as long as or longer than its code | style Q2, likely | S7, unsure | insp. both | style | A adds that part of it restates `sign_on`'s |
| 8 | `.skip(1).step_by(2)` picks test profiles by position | style Q7, likely | S5 (second half), likely | insp. both | style | None |

## Only A

| # | Finding | Severity, confidence | Evidence | Class |
|---|---|---|---|---|
| 9 | `BesideApex` encloses more loosely than the reading it replaces, and the corner arm has no fallback: 26 of 4,392 and 14 of 3,535 corner readings lost, so "only refused to certified" is false per reading | MINOR 1, sure | Dem. | code (precision) |
| 10 | `curves_off` in the carrier arm (`inj:22834`) is unpinned: any curvature passes with every row green | MINOR 2 (first bullet), sure | Dem. | test-gap |
| 11 | DESIGN's list of the body's tangencies (`docs/DESIGN.md:1200-1229`) omits or refuses the cusp case, so "no ratified text changes" needs a second look | MINOR 4, likely | insp. | doc / design |
| 12 | The test door checks shared edges only: a face moved off a shared apex vertex is trusted by key, with no panic | NOTE 7 (main part), unsure | insp.; A's 24 slid asks showed no false `Embedded` | test support |
| 13 | `Boundary::ends_at` shares its name with an unrelated `ends_at` | style Q1, sure | insp. | style |
| 14 | `cusp_profiles` repeats profiles two other tests hold | style Q1, sure | insp. | style |
| 15 | `sign_on`'s "One side" bullet (`inj:21410`) omits the second-order reading | style Q4, sure | insp. | doc / style |

## Only B

| # | Finding | Severity, confidence | Evidence | Class |
|---|---|---|---|---|
| 16 | `a.collapsed()?` in the side arm (`inj:21601-21604`) is unpinned | MINOR 2, sure | Dem. | test-gap |
| 17 | `read_apart`'s comment (`inj:23331-23334`) is wrong: the arm above it accepts `(Clear, Curves)` | MINOR 4, likely | insp. | doc |
| 18 | Dropping `(high \|\| low)` in `ends_at` survives every row: no fixture has neither end | NOTE 5, sure | Dem. | test-gap |
| 19 | The reach's `few_ulps` concession now extends to corner cells, and at large parameters exceeds ε (1.75e-9 m at 1e6) | NOTE 6, sure | Dem. | code, disclosed limit |
| 20 | `side_on(.., false)` (`inj:3931`) does not divide by `\|n\|`; out of reach with unit normals, predates the PR | NOTE 10, sure | Dem. | code, latent |
| 21 | Test-only `signed` hand-copies `first_order`'s filter | S1, marked, sure | insp. | style |
| 22 | `of`'s `hi ≤ apex.hi()` rests on a side placement nothing ties to it, and "ρ > 0 everywhere off the vertex" is short by the enclosure's width off a horn | S3, likely | insp., with a probe that hit it | style / doc |
| 23 | `a_sheet_past_half_a_turn…` accepts any `Refused(_)` | S5 (first half), likely | insp. | style / test |
| 24 | "Measured once on the whole walk" has nothing that goes red, and the reason is not at the claim | S6, unsure | insp. | style / claim |

## Pairings I was unsure of

- **9 against 5 (kept apart).** A's own style section calls MINOR 1 "the duplicate", and one fix (use `jet_along`) would settle both. B raises the duplication but never the lost precision or the missing fallback. Merged under dedup, 9 joins 5 as bilateral, with MINOR against a style item: 8 bilateral, 6 only A.
- **6 (paired).** Both describe the leaned plane conceded within ε. A's stress is how far along the axis, B's is per-cell deciding of `A` against DESIGN's depth. Read strictly, they are two findings: 7 bilateral, 8 only A, 10 only B.
- **11 against B's NOTE 8 (kept apart).** Both ask whether the cusp reading fits the ratified text, but A cites the list of contacts and tier 3's missing fact, B the depth rule.
- **4 and 12 (A's NOTE 7 split).** B's NOTE 7 matches A's on the panic, not on the shared vertex the door leaves unchecked. Unsplit, it is one bilateral finding: 8 bilateral, 6 only A.
- **18 (only B).** A lists the same mutant under "Not checked" as having no result. That is a disclosed gap, not a finding.
- **19 (only B).** A fuzzed the same claim to parameters of 1e6 and reports that no cell newly loses part of a face. That is in tension with B's measured extension of the concession to corners. A raised nothing, so it is not bilateral; the difference may be only in whether a loss within the touch counts. The adjudicator should look.
- **24 (only B).** A calls the dropped row disclosed and right to drop. It raises no fault.
- **The PR body's "each guard was removed in turn … red" (not counted separately).** Both call it false or incomplete, through different guards (A: 10 and 2; B: 16). Neither numbers it. Counted as its own claim-only finding, it would add one bilateral.

## Totals

| | Count | Findings |
|---|---|---|
| Distinct findings | 24 | |
| Bilateral | 8 | 1–8 |
| Only A | 7 | 9–15 (3 MINOR, 1 NOTE, 3 style) |
| Only B | 9 | 16–24 (2 MINOR, 3 NOTE, 4 style) |
| Severity divergences | 1 | 2 (A MINOR, B NOTE) |
| Fact divergences | 1 among bilaterals | 6; also the tension noted at 19 |

**Tally (rule 6): nothing qualifies.** No finding in either report is raised as MAJOR, so clause (a) fails for all of them, whichever way the unsure pairings go. Nothing in the reports shows an interrupted review; whether the pair is fair under rule 4 is not visible to the coder.
