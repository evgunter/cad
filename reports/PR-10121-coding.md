X = review A (R1), Y = review B (R2).

# Blind correspondence coding: X vs Y

Sources: X.md, Y.md, rule 6 only. DEM = demonstrated by execution, INSP = by inspection. "style" = Style section, no severity.
Unit: a finding is coded by its headline defect. A secondary defect inside it that the other side raised is coded as its own row.

## Bilateral (12)
| # | Defect | X | Y | Match |
|---|---|---|---|---|
| B1 | `Together` over the longer of two arcs past a half turn (far-distance tie) | MAJOR 2, DEM | MAJOR-1, DEM | full |
| B2 | Wall lane tests squareness at the point only; the door takes one normal, no face | MAJOR 3, DEM (false `Together`, false side) | NOTE-7, INSP | partial, see P1 |
| B3 | Other edge comes back and crosses the part; `AllOnSideOrZero` still claimed | in MAJOR 4 (second pose), DEM | MINOR-2, DEM | full for this defect, see P2 |
| B4 | `InBand(None)` carries an unread; topo callers turn it into "no departure" | NOTE 10, INSP | NOTE-8, INSP | full |
| B5 | Hosted gate is green with every job skipped (draft) | NOTE 11, INSP | NOTE-9, INSP | full |
| B6 | Cost of a spent budget (about 0.3 s optimised) | claim 9, DEM | NOTE-10, DEM | full |
| B7 | Rows do not hold terms of the bounds (`slack`, `κ·d ≤ ½`, `stated_apart` between-stations) | MINOR 7, DEM | MINOR-3 and claim 12, DEM | partial: these three shared; Y adds `astray`, foot error, `curl` bend. Same gap, counted once |
| B8 | Rows do not hold the cut at the other edge's reach (`first_out`) | MINOR 7, DEM | MINOR-4, DEM | full |
| B9 | The PR's search is narrow: origin, one plane, from `Start` | rubric, INSP | style Q3, INSP | full; Y adds oracle and panic remarks |
| B10 | `far_distance` duplicates `edge_reach_bounds` | style Q1, INSP | style Q1, INSP | full |
| B11 | `edge_side` hard to follow (triples and flips / indices and arrays) | style Q7, INSP | style Q7, INSP | partial: same readability defect, different emphasis |
| B12 | `Unsettled` merges budget and crease; a caller cannot tell | scope, INSP | "Using it", INSP | full |

## Partial matches that affect the tally
- **P1 (B2).** X's cone case (a cosine of 1/2 accepted, so wall distance understates edge distance) is not in Y, which says the lane is right for cones. Chosen BILATERAL: both fall under X's one headline, the wall standing in for the edge.
- **P2 (B3 / X2).** X's MAJOR 4 headline is the floor's value; Y never faults it and calls claim 5 held at the known point. The crossing is only a secondary pose in X. Chosen SPLIT: different causes, and fixing the crossing would not lower the floor.

## Unilateral, X (11)
| # | Defect | Severity | Class | Evidence |
|---|---|---|---|---|
| X1 | Closed edge leaving by its stop reads the wrong side (`departed`/`held`); includes style Q4. Y coded claim 7 "held by inspection, not run" | MAJOR 1 | code | DEM |
| X2 | `SomeNonzero`'s floor is not a lower bound on distance to the edge; includes style Q5 | MAJOR 4 | code | DEM |
| X3 | Planar `Together` ignores the offset along the normal | MINOR 5 | code | DEM |
| X4 | Returning edge in the band is refused as `Unsettled`; refusal classes incomplete (cusp part INSP). Not B12: wrong name, not a merged one | MINOR 6 | contract-API | DEM |
| X5 | Other surviving mutants (`apart` bend, `nothing_nearer` 3, square test at 0, skipped stretch, `whole`, middles) | MINOR 7 | test-gap | DEM |
| X6 | Run count in the PR body does not add up | MINOR 8 | doc | X says DEM; it is a reading of the source |
| X7 | "From the same part" false on a tie in reach; includes style Q2 `edge.rs:253` | NOTE 9 | doc | DEM (row dropped) |
| X8 | `EdgeSide::Apart` doc "from the point on" claims too much | claim 3 | doc | INSP |
| X9 | `departed` is long, with mutable state read far off | style Q7 | code | INSP |
| X10 | `a_spent_budget_refuses` and one more assert only `is_err()` | style Q3 | test-gap | INSP |
| X11 | Module doc omits the 60° allowance | style Q2 | doc | INSP |

## Unilateral, Y (18)
| # | Defect | Severity | Class | Evidence |
|---|---|---|---|---|
| Y1 | `Apart` does not order directions near a straight angle, and carries no sign or claim. Not X8: that is about extent | MINOR-5 | contract-API | DEM |
| Y2 | Same geometry in different spline nets refuses past about 0.1 m (4 mm at 1e-12); includes style Q6 on the figure | MINOR-6 | code | DEM |
| Y3 | Wall side flip held by no row | MINOR-4 (part) | test-gap | DEM |
| Y4 | `Apart` angle threshold held by no row (41° mutant). Not X5: that drops the bend | claim 12 | test-gap | DEM (survivor only) |
| Y5 | Known point between straight edges is a piece end, not the far end | deviations | contract-API | INSP |
| Y6 | `EdgeRun` fields public and unchecked | "Using it" | contract-API | INSP |
| Y7 | `Clear`/`Together` do not say which edge was read | "Using it" | contract-API | INSP |
| Y8 | Unread classes disclosed but not scheduled in `work/` | style Q6 | doc | INSP |
| Y9 | `flipped` duplicates `NonzeroSign::flip` | style Q1 | code | INSP |
| Y10 | `signed_range` repeats `piece_range`'s formula | style Q1 | code | INSP |
| Y11 | `Positive => lo, Negative => −hi` spelled twice | style Q1 | code | INSP |
| Y12 | `far_distance` and `first_out` each loop over stations | style Q1 | code | INSP |
| Y13 | `first_out` doc states a sampled cut as fact | style Q2 | doc | INSP |
| Y14 | Search accepts `Apart` with no check | style Q3 | test-gap | INSP |
| Y15 | `a_spent_budget_refuses` pins a refusal, yet alone holds the curvature bound. Not X10: same row, other defect | style Q3 | test-gap | DEM (mutants) |
| Y16 | Module doc "no point is stepped over" | style Q5 | doc | INSP |
| Y17 | `Walked::Spent`/`unsettled` pass a refusal's reading as an optional number | style Q7 | code | INSP |
| Y18 | `HALVINGS`, `STATIONS`, `SHARES` values unexplained | style Q7 | code | INSP |

## Tally candidates, rule 6 (a) to (d)
- **X: 2.** X1 (closed edge, wrong side) and X2 (floor not a bound). Both unilateral MAJOR, code, distinct defects, red probes reported.
- **Y: 0.** Its only MAJOR is bilateral (B1).
- **Sensitivity.** If P2 is not split, X2 joins B3 and X has 1. If P1 is split, the cone case is a unilateral MAJOR with a red probe and X has 3.
- Condition (e), fair pair, was not assessed. Execution is as each report states; nothing was rerun.

## Totals
Bilateral 12. Unilateral X 11 (2 MAJOR, 4 MINOR, 1 NOTE, 4 without severity). Unilateral Y 18 (0 MAJOR, 3 MINOR, 15 without severity). Tally X 2, Y 0.
