# Correspondence coding: reports A and B, head 4df73ac1564

Coded blind under rules 6 and 7. Both verdicts are APPROVE-WITH-FIXES. Neither report raises a MAJOR.

`Dem.` = demonstrated by execution; `insp.` = by inspection. Style items carry no ladder severity and are marked `style`. Composite findings are split where their parts are separate defects; duplicates within a report are merged. `inj` = `crates/topo/src/injective.rs`.

## Bilateral

| # | Finding | A | B | Evidence | Class | Divergence |
|---|---|---|---|---|---|---|
| 1 | The body row `a_horn_whose_arcs_cross_again_beside_its_vertex_refuses` (`tier3_tests.rs:2189`) guards nothing of this PR, though the closed tracker row lists it as a guard | MINOR 2, sure | M3 MINOR, sure | Dem. both | test-gap / doc | None. A names a flipped tie among its surviving mutants; B names the horn code off. Both put it down to the 1e-2 lean being decided at first order (B: "not traced"). |
| 2 | Reading the slide of one curve only leaves every row green (`inj:17546-17547`); `a_horns_tip_…` moves both arcs together | MINOR 3, sure | M1 MINOR (first half), sure | Dem. both | test-gap | None. A dropped each curve in turn; B dropped the second only. |
| 3 | The cross-again row (`inj:75015`) has no point between 0.1 ε and 3 ε | MINOR 4, sure | N5 NOTE, sure | A dem. (gate loosened to 2 ε passes it); B states no run | test-gap | **Severity: MINOR against NOTE.** **Fact:** B adds that `order_two`'s own row pins 0.5 ε and 2 ε. A speaks of this row only and does not say whether another row catches its mutant. |
| 4 | `curves_corner`'s doc (`inj:17310-17313`) still says an undecided lean is held by no quadrant | MINOR 5, sure | M2 MINOR, sure | insp. both | doc | None |
| 5 | The module's list of concessions (`inj:220`) gives the depth at a straight-angle corner only | MINOR 5, sure | M2 MINOR, sure | insp. both | doc | None. B adds that the slide is missing from the list. |
| 6 | At a vertex alone `horn_axes` (`inj:17617`) takes horn or complement from the tie's sign alone: a tie of the wrong sign presents the complement | Claim 2: held, "which is the design"; no finding | N1 NOTE, sure | Dem. both (A 30/30; B 13 random cases) | contract / doc | **Severity: held as designed against NOTE.** Same fact. B wants the dependence stated in the doc and adds that `horn_beside` refuses such a tie. |
| 7 | The horn-tip tracker row says 12 plane pairs for `a_trace_between_two_edges_…`, the PR body says three | NOTE 6, sure | N4 NOTE, sure | insp. both | doc / claim | B says the body explains the different base and the row does not; A reports only the mismatch. |
| 8 | The PR files `a-thin-strips-far-edge-…` (P1), which the body never mentions | NOTE 6, sure | N3 NOTE, sure | insp. both | doc / claim | None |
| 9 | The tie's side (horn or complement) is derived again at each site | style Q1, "most important", likely (also in the idiom rating) | style Q1, "matters most", sure (also in the idiom rating) | insp. both | style | **Fact:** A counts two sites (`horn_axes`, `horn_beside`) and says the reading already exists in tier 3 (`rest_facts.rs:178`, `turn_about`, `tied_vertex.rs:420`). B counts three (adding the `horn` closure in `present_vertex_corner`, `inj:17276`) and points to `horn_graph` and `lens_leaves`. |
| 10 | The traversal-to-face-side lines are written twice (`present_curves_corner`, `horn_axes`) | style Q1, sure | style Q1, sure | insp. both | style | None |
| 11 | `horn_axes` runs twice per corner, and eagerly at corners at an angle (`inj:17371`, `17551`) | style Q7, sure | style Q7, sure | insp. both | style | None. A adds that its second chart is taken and ignored. |
| 12 | `leaves_curve`'s doc is over-long | style Q2, unsure | style Q2, likely | insp. both | style | A adds that its "dropping both leaves every row green" was not re-checked with a horn; B that the horn section repeats `graph_read`'s step 1. |

## Only A

| # | Finding | Severity, confidence | Evidence | Class |
|---|---|---|---|---|
| 13 | `horn_axes` (`inj:17617`) concedes a dip past ε with no depth decision: arcs whose tie has the right parting but whose lean is undecided to the wrong side cross again 2.2–2.4 ε deep, and are certified apart from a sector behind the vertex. The bound (about 2.5 ε) is written nowhere and no row covers it | MINOR 1, likely | Dem. on a fixture; that tier 3 keeps such a tie is by inspection, not shown on a body | code / contract |
| 14 | `present_curves_corner`'s doc (`inj:17494`) gives only the leaned axes and a sector decided on the tangents | MINOR 5, sure | insp. | doc |
| 15 | `docs/predicate-dimension-audit.md:835`, `:842` do not name the new readers | MINOR 5, unsure it must | insp. | doc |
| 16 | The closed tracker row says topo's fast set has 12 reds, the body says 2 | NOTE 6, sure | insp. | doc / claim |
| 17 | Good horns beside an arc are refused where the curvatures are within 1e-4 of each other, and so is a real corner of 1e-4 rad; not stated | NOTE 7, unsure it matters | Dem. | code (completeness) |
| 18 | The slide is read in `present_curves_corner` only, not at a line-and-curve corner; disclosed, left to PR 10100 | NOTE 8, confidence not given | insp. | code, disclosed limit |
| 19 | Two horn readers concede differently: `lens_leaves` at the tie's arm, the new one at a depth within ε | style Q1, unsure | insp. | style |
| 20 | "Fast set never reaches it" is a measurement with no guard | style Q6, sure | insp. | style / claim |

## Only B

| # | Finding | Severity, confidence | Evidence | Class |
|---|---|---|---|---|
| 21 | Skipping the slide check at corners at an angle leaves all 830 fast `injective` tests green; the row tries horns only | M1 MINOR (second half), sure | Dem. | test-gap |
| 22 | `present_corner` step 1's doc (`inj:14636-14643`) covers a straight angle or a line's horn, not a horn of two arcs | M2 MINOR, sure | insp. | doc |
| 23 | `quadrant`'s comment (`inj:18044`) says "Two legs at an angle" | M2 MINOR, sure | insp. | doc |
| 24 | On a cylinder an end pin and a pcurve residual, each within ε, could add past ε in the slide and refuse a finished corner; no body found | N2 NOTE, unsure | insp. | code (completeness) |
| 25 | The two arms ending `present_curves_corner` differ only in `axes` | style Q7, likely | insp. | style |
| 26 | `horn_of_two_arcs` and `arc_horn_off` build nearly the same fixture | style Q3, sure | insp. | style |

## A's MINOR 1 against B's claim 2 and N1

**Not the same finding, and no measured fact conflicts. The conclusions are at odds.**

| | A's MINOR 1 (13) | B's N1 (6) |
|---|---|---|
| The tie | Right parting (curvature), lean undecided to the wrong side | Wrong sign |
| What is read | The right sector, less a dip of 2.2–2.4 ε; A says "never a wholesale complement" | The whole complement |
| Can tier 3 hand it over? | A: yes, by its reading of `tied_vertex.rs`; not shown on a body | B: "should never keep such a tie" |
| Asked for | A written bound and a row, or a depth decision | A sentence of doc |

- **Common ground.** Both rest on one fact: `horn_axes` decides on the tie alone, where `horn_beside` decides more and refuses the same input. The code at the head reads that way: `horn_axes` has only the sign of `past`, with no call to `bends_onto_face`.
- **B's claim 2 does not test A's case.** B's check is that no certified sector held the horn's ray. A's sector lies behind the vertex, so it would not hold the ray and would pass that check.
- **B's depth measurements are of the other path.** Its 0.96 ε maximum and its 0.999/1.001 ε turn are beside a shared arc, where A gets the same answer. B reports no depth measured at a vertex alone.
- **Where they conflict.** B says claim 2 "holds, given tier 3's tie" and that it found no wrong certificate, unqualified. A limits "no wrong certificate" to the beside-arc path and reports a few-ε gap at the vertex alone. B does not say it looked for that gap there.

## Pairings I was unsure of

- **13 and 6 (kept apart).** Merged as "`horn_axes` trusts the tie alone", they are one bilateral finding, MINOR against NOTE: 12 bilateral, 7 only A, 6 only B.
- **6 (bilateral).** A demonstrated the fact and mentioned it, so by rule 6 it is not unilateral, but A raised no fault. Counting only faults raised: 11 bilateral, 8 only A, 7 only B.
- **2 and 21 (B's M1 split).** The two mutants are separate and A ran only the first. Unsplit: 12 bilateral, 8 only A, 5 only B.
- **4, 5, 14, 15, 22, 23 (the doc lists split by site).** Taken as one "stale docs" finding each: 11 bilateral, 6 only A, 4 only B.
- **19 (only A).** B names `lens_leaves` as a place to look for sharing, not as conceding differently.

## Claims that differ without being findings

- **Where the dip turns beside an arc.** A: "exactly 1.0 ε", refused from 1.0 ε up. B: read at 0.999 ε and refused at 1.001 ε at curvatures ±1, but at 1.9 it turns between 0.99 ε and 0.999 ε. A did not test 1.9.
- **The seam at 1e-12.** A reports it red; B's run had not finished. No conflict.
- **Ratings (idiom, tests, honesty).** A 3, 3, 4; B 4, 4, 4.

## Totals

| | Count | Findings |
|---|---|---|
| Distinct findings | 26 | |
| Bilateral | 12 | 1–12 |
| Only A | 8 | 13–20 (3 MINOR, 3 NOTE, 2 style) |
| Only B | 6 | 21–26 (3 MINOR, 1 NOTE, 2 style) |
| MAJOR | 0 | |
| Severity divergences | 2 | 3 (A MINOR, B NOTE), 6 (A held, B NOTE) |
| Fact divergences among bilaterals | 2, both of extent | 3 (whether another row pins the gate), 9 (two sites or three, and which existing reading) |

**Tally (rule 6): nothing qualifies.** No finding is raised as MAJOR, so clause (a) fails for all of them, whichever way the unsure pairings go. B says it stopped one of its own topo runs early; neither report shows an interrupted review. Whether the pair is fair under rule 4 is not visible to the coder.
