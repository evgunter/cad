# PR 10284: blinded correspondence coding

Sources: `blind10284/A.md`, `blind10284/B.md`, coded under `blind10284/protocol.md` rules 5 to 7. Nothing else was read; findings are coded as reported, not checked against the code.

Verdicts: **A: APPROVE-WITH-FIXES. B: APPROVE-WITH-FIXES.** Both report no wrong certificate and no MAJOR.

## 1. Findings

STYLE is a point in a report's Style section with no severity. "-" means not raised. A numbered finding that holds several distinct points is split, each part keeping its parent's severity.

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | `horn_graph` passes `[None, Some(th.end)]`, so a tie naming the parallel's other end is read from the curve and refused by the other two readings (A MINOR 1; B NOTE 1) | MINOR | NOTE | DEM | DEM | BILATERAL |
| 2 | No row holds the tie-end pin at 17204: `[None, None]` leaves all three rows green (A MINOR 1, which adds the same for 19695; B MINOR 3) | MINOR | MINOR | DEM | DEM | BILATERAL |
| 3 | The `or_else` fallback in `present_line_corner` replaces a decided `Structural` with `Local`, against `horn_graph`'s caller's policy (A MINOR 2; B MINOR 1) | MINOR | MINOR | DEM | DEM | BILATERAL |
| 4 | The vertex path has no fall-through: a tied corner opening by a decided amount was read as an ordinary quadrant and is now `Local` (A MINOR 3). B counts 61 asks lost with the reading on (claim 5) but names no cause and raises no finding | MINOR | - | DEM | - | UNILATERAL A |
| 5 | `opens` refuses a curve leaning into its face, where nothing dips (A MINOR 3, "reads the rate by its size"; B NOTE 4) | MINOR | NOTE | INSP | DEM | BILATERAL |
| 6 | The beside-an-edge row tests 0.1 ε then 30 ε, so it does not pin the ε threshold (A MINOR 4; B MINOR 3) | MINOR | MINOR | INSP, with the threshold measured | INSP, with the threshold measured | BILATERAL |
| 7 | The drum's must-refuse row cannot tell its reason; both drum rows guard nothing in this diff, and the name is not what is asserted (A MINOR 5). B reports that both rows pass with the reading on and off, as the body says, and raises no finding | MINOR | - | DEM | - | UNILATERAL A |
| 8 | Two ties that disagree: the first stored wins, in `LensVertex::tied` (A NOTE 1; B NOTE 2) | NOTE | NOTE | DEM | DEM | BILATERAL |
| 9 | `opens`' reach cut to 1e-9 leaves every row green (A NOTE 2) | NOTE | - | DEM | - | UNILATERAL A |
| 10 | The quadrant's copy scan is held by no row alone, as the body discloses (A NOTE 2; B MINOR 3) | NOTE | MINOR | DEM | DEM | BILATERAL |
| 11 | `reach_holds_only` is also green alone, red only together with the copy scan, and not disclosed (A NOTE 2) | NOTE | - | DEM | - | UNILATERAL A |
| 12 | The row's "red if a tied curve's copies are not looked for" is true of `lens_leaves` only (A NOTE 2) | NOTE | - | INSP | - | UNILATERAL A |
| 13 | The module docs' depth concession (`:230-238`) still says "a horn of two curves" though the audit row was updated (A NOTE 3; B MINOR 2) | NOTE | MINOR | INSP | INSP | BILATERAL |
| 14 | `parallels_horn`'s doc gives the wrong fall and the wrong `tan φ` (A NOTE 3) | NOTE | - | INSP | - | UNILATERAL A |
| 15 | `parallels_are_lines`' doc "whose metric is one all over" reads as unit metric (A NOTE 3) | NOTE | - | INSP | - | UNILATERAL A |
| 16 | One rule, reading a horn from the tie, is asked in a different order at each site (A Style ★, three orders; B Style Q1, four policies, adding the vertex corner) | STYLE | STYLE | INSP | INSP | BILATERAL |
| 17 | The uncovered case, a cylinder's horn of two curves beside a shared one, has no open tracker row, and `horn_beside` lost its link (A Style ★; B MINOR 4 and Style Q6) | STYLE | MINOR | INSP | INSP | BILATERAL |
| 18 | Two spellings of "is this a horn" in one function, the `horn` closure and `horn_ray` (A Style) | STYLE | - | INSP | - | UNILATERAL A |
| 19 | `parallels_are_lines` is not the one home it is named as: `lens_reading` keeps its own gate and closure (A Style) | STYLE | - | INSP | - | UNILATERAL A |
| 20 | The straight edge is derived twice (A Style) | STYLE | - | INSP | - | UNILATERAL A |
| 21 | `(onward, above): (bool, bool)` parameter (A Style) | STYLE | - | INSP | - | UNILATERAL A |
| 22 | Fixture boilerplate three times in the new rows (A Style) | STYLE | - | INSP | - | UNILATERAL A |
| 23 | The closed row's id still says two arcs, which its own text denies (A Style; B Style Q7) | STYLE | STYLE | INSP | INSP | BILATERAL |
| 24 | "A plane's horn" at five other places where a cylinder's is now read too (B MINOR 2, Style Q4) | - | MINOR | - | INSP | UNILATERAL B |
| 25 | No row holds `horn_graph`'s `column == Axis::U` guard (B MINOR 3) | - | MINOR | - | DEM | UNILATERAL B |
| 26 | `present_vertex_corner` does not check `slides_within` where `present_curves_corner` does; a vertex 1,000 ε along the ray is still read (B NOTE 3) | - | NOTE | - | DEM | UNILATERAL B |
| 27 | "`topo`'s fast set" in the body is the library's alone; the integration binary is not said to be unrun (B NOTE 5) | - | NOTE | - | DEM | UNILATERAL B |
| 28 | `horn_graph` takes the parallel's face side from the curve's, where its own traversal gives it (B Style Q2) | - | STYLE | - | INSP | UNILATERAL B |
| 29 | `parallels_are_lines` is documented as a chart fact but works as the feature's switch (B Style Q5) | - | STYLE | - | INSP | UNILATERAL B |

Tally candidates (rule 6): none. No finding is a MAJOR in either report.

## 2. Contradictions

1. **The body's 4,789 tests and the cubic prism.** A: "I count 4,789 with it" (under Not checked). B: the 4,789 is the library's "less the cubic prism" (NOTE 5). Both cannot be right.
2. **Whether `parallels_are_lines` is one home.** A: it "is not the one home it is named as" (row 19). B, under Ratings: it "gives the scope one home".
3. **Claim 5.** A: "False at unit level", citing reads that became refusals and the changed refusal kind. B: "holds for certificates, with one exception in refusal kind". The evidence agrees more than the headings do: B also counts 61 lost asks, and both think a tie tier 3 keeps does not reach them.

Differences that need not conflict:
- Library reds under the `ci` profile: A has three, all in the census; B has two in the fast set (of six, four outside it), matching the body's count. B's run used the default profile.
- The dip conceded beside an edge: A about 4e-9 ε; B at most about ε/40 with the sagitta past 10 ε. A's is a figure for its fixture as far as the report says, B's a bound.
- Accumulation (claim 3): A says nothing sums over two faces; B says a vertex gap and a dip are both conceded, 1.8 ε in all. These are different sums.

Within B: "11 of 13 mutants go red" leaves two survivors, while MINOR 3 lists three (rows 2, 25 and 10). B does not say whether the copy scan is one of the 13.

## 3. Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 3 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |

## 4. Counts

As each report numbers them:

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 0 | 5 | 3 |
| B | 0 | 4 | 5 |

Over the 29 distinct findings in section 1: **11 bilateral, 18 unilateral (12 A, 6 B).**

- Bilateral with different severity: 5 (rows 1 and 5, A MINOR and B NOTE; rows 10 and 13, A NOTE and B MINOR; row 17, A STYLE and B MINOR).
- Unilateral A: 2 MINOR (rows 4, 7), 5 NOTE (9, 11, 12, 14, 15), 5 STYLE (18 to 22).
- Unilateral B: 2 MINOR (rows 24, 25), 2 NOTE (26, 27), 2 STYLE (28, 29).
