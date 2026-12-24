# PR 10376: blinded correspondence coding

Sources: `A.md`, `B.md` and `protocol.md` (rules 5 to 7) in this directory; nothing else was read. `DUAL-REVIEW-PROTOCOL.md`, which holds the full BILATERAL / UNILATERAL criteria, was not among them, so the plain sense is used: BILATERAL means both reports raise the same defect or observation, even if severity, evidence or extent differ.

Verdicts: **A: NOT-MERGEABLE-AS-IS. B: APPROVE-WITH-FIXES.**

Line numbers without a file are in `crates/topo/src/injective.rs`. "Style" and "unlabelled" mean the report gave no severity. "—" means not raised.

## 1. Findings

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | `parts_beside` cuts a reflex (270°) visit to one side of the rim's line and loses the rest of its sector; its other edge clips nothing, so `convex` never refuses, and the doc claims the case is covered. A: MAJOR 1 (`:9633`, `:9526-9533`, `:9543-9546`). B: MAJOR 1 (`:9531-9533`, `:9659-9670`). A alone shows wrong pair certificates (348); see 2.1 | MAJOR | MAJOR | DEM (coverage row and certified pairs) | DEM (presentation only) | BILATERAL |
| 2 | A cell exactly one turn wide between a seam's two uses reads `Vacuous`, which certifies any pair; escaped only by an ulp. A: MINOR 1 (`:9583-9585`, `:9524`). See 2.2 | MINOR | — | DEM | — | UNILATERAL A |
| 3 | PR body and tracker say no known Boolean brings a tied ruling that stops inside a cylinder's wall; `slit_block` does. A: MINOR 2 | MINOR | — | DEM | — | UNILATERAL A |
| 4 | With both ends of the rim in the cell, `parts_beside` falls back to parts by use with the whole boundary, against its doc (A) or the plane reader's guards (B). A: MINOR 3 (`:9650`). B: MINOR 2 (`:9645-9657`, `:12207-12229`). B alone adds the no-walk fallback and the missing check that each use is made by exactly one visit | MINOR | MINOR | INSP | INSP for the mismatch; effects of the fallback run | BILATERAL |
| 5 | `Zero::beside` (`:5278`) names a part only when its zero is on exactly `[edge]`, so some parts keep the class and no use. A: NOTE 1 (side merged from two edges). B: NOTE 3 (`use None` on two fixtures). Same cause, different instances | NOTE | NOTE | INSP | DEM (consequence unsure) | BILATERAL |
| 6 | Two full circles at one vertex on different axes (torus) both get `VertexKey::default()`, so `corners` finds a false corner at the null key. A: NOTE 2 (`:1445`) | NOTE | — | INSP | — | UNILATERAL A |
| 7 | `VertexKey::default()` as "no vertex" is a convention, not a type. A: Style Q7. B: S3 (`:1445`) | Style | Style | INSP | INSP | BILATERAL |
| 8 | Reading a chart's own seam costs extra work and brings no new refusal. A: NOTE 3 (one more split at the root). B: NOTE 4 (drum row about +15%). See 2.2, 2.3 | NOTE | NOTE | DEM | DEM | BILATERAL |
| 9 | Break table otherwise reproduces, but omits that dropping the minus side also reds `every_visit…`. A: "The break table". B: NOTE 5 | Unlabelled | NOTE | DEM | DEM | BILATERAL |
| 10 | The seamed-drum body row cannot go red for this change (disclosed). A: "The break table" (`a_wall_on_both_sides…`). B: S5 ("the drum row"). That these are the same row is inferred | Unlabelled | Style | DEM | DEM | BILATERAL |
| 11 | Dropping only the cell's narrowing, keeping the skip of empty cuts, turns nothing red: the cut is unguarded. A: "The break table" | Unlabelled | — | DEM | — | UNILATERAL A |
| 12 | `every_visit…` does not see the plus side dropped. B: S5. A's break results agree but A does not raise it as a gap | — | Style | — | DEM | UNILATERAL B |
| 13 | No whole body found that goes wrong. A: verdict, MAJOR 1 "Reach", MINOR 1. B: NOTE 6, which adds that its bodies are weak evidence and that chords at ±1e-4 refuse `BracketBudget` after 479 s | Unlabelled | NOTE | DEM | DEM | BILATERAL |
| 14 | Reds in the topo tests run are also red with the reading off, so not this change's. A: "Topo fast set" (12 reds, partial run). B: NOTE 7 (1 red, 1,267 filtered tests). Different test sets; neither compared a base | Unlabelled | NOTE | DEM | DEM | BILATERAL |
| 15 | Planes unaffected: `Along::side` is set only on `Zero::Side`, so `use_of`'s corner arm changes nothing there. B: NOTE 7 (`:11695`, `:11981`) | — | NOTE | — | INSP | UNILATERAL B |
| 16 | `Presentation::Sectors` doc still says a plane face's parts only (`:5869`). A: Style Q4. B: MINOR 8 | Style | MINOR | INSP | INSP | BILATERAL |
| 17 | `stuck`'s doc is stale: "a plane's pieces: none's zero is a curve" (`:27577`). A: Style Q4 | Style | — | INSP | — | UNILATERAL A |
| 18 | `posed_use`'s doc is stale: "`present_chart` passes it by" of a seam (`:10145`). B: MINOR 8 | — | MINOR | — | INSP | UNILATERAL B |
| 19 | `crates/topo/README.md` says nothing of the new chart reading. A: Style Q5 (`:736`). B: MINOR 8 | Style | MINOR | INSP | INSP | BILATERAL |
| 20 | Three items under "What still does not read" have no tracker row. B: MINOR 8, S6 | — | MINOR | — | INSP | UNILATERAL B |
| 21 | Both body rows are outside the fast set (`.config/nextest.toml:3165-3166`). B: MINOR 8 | — | MINOR | — | INSP | UNILATERAL B |
| 22 | Two readers turn visits into parts, `sectors` and `parts_beside`, and they differ. A: Style Q1. B: S1 | Style | Style | INSP | INSP | BILATERAL |
| 23 | The soundness doc of `present_two_sides` rests on an invariant nothing enforces. A: Style Q2. B: S2 | Style | Style | INSP | INSP | BILATERAL |
| 24 | The `placed_line` match and its error mapping are copied. A: Ratings, idiom line (`:9572`, `:9773`). B: S4 (`:9571-9577`, `:9772-9783`) | Style | Style | INSP | INSP | BILATERAL |
| 25 | `parts_beside` already names another idea at `injective/near_run.rs:132`. B: S4 | — | Style | — | INSP | UNILATERAL B |
| 26 | `with_visit` marks "bounds nothing" with `arc = None`, elsewhere null scaffolding; `Boundary::collapsed` would count both ends. B: S3 (`:1430`, `:2186`) | — | Style | — | INSP | UNILATERAL B |
| 27 | Each part clones the whole `Boundary`, per visit and per use, in every cell. A: Style Q7 | Style | — | INSP | — | UNILATERAL A |
| 28 | Three new rows rebuild the same closures in an 88k-line file. B: S7 | — | Style | — | INSP | UNILATERAL B |
| 29 | `on_both_sides` reads `piece.local.edges`, not `walls()`, so a piece presented toward the edge keeps the old path (disclosed). B: S8 | — | Style | — | INSP | UNILATERAL B |

A's list of missing tests (Ratings) restates rows 1, 2 and 4 and is not coded again.

## 2. Contradictions

1. **Whether the lost sector (row 1) yields a wrong certificate.** A reports 348 certified cell pairs that really cross, with a chord wall on the ruling as the partner. B says there is no wrong certificate: the wall past `V` is refused, and a plane through an iso rim meets the face only on the cut line, so only a non-coaxial cone or a spline (not built) could enter the lost part. A's partner is a planar case B rules out. A ran its pairs; B's general claim is an argument. This matches the difference in verdict. Both agree that no body is known to go wrong.
2. **A full-turn face sharing its own seam (rows 2, 8).** A: the cell `(a, a + TURN)` reads `Vacuous` at all 4,000 bearings, and a full-turn root cell is now `Local`. B: at 2,000 seam angles by 4 cells, each cell reads one piece, the whole cell, and "Claim 3 holds". B does not give its cells' widths, so these may be different cells; the reports cannot settle it.
3. **Putting the seam exception back (row 8).** A: it changed none of the rows run, the plate row included. B: excluding seams turned the plate row red. B calls its stand-in for the exception wrong, so the two probably ran different exceptions.

## 3. Ratings

| Rubric | A | B |
|---|---|---|
| Idiom and structure | 3 | 3 |
| Test quality | 4 | 4 |
| Doc / comment honesty | 4 | 4 |

## 4. Counts

By each report's own labels:

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 1 | 3 | 3 |
| B | 1 | 2 | 5 |

B's MINOR 8 bundles five doc points (rows 16, 18, 19, 20, 21), and its NOTE 7 two (rows 14, 15).

Of 29 distinct findings: **14 BILATERAL** (rows 1, 4, 5, 7, 8, 9, 10, 13, 14, 16, 19, 22, 23, 24), **6 UNILATERAL A** (2, 3, 6, 11, 17, 27), **9 UNILATERAL B** (12, 15, 18, 20, 21, 25, 26, 28, 29).

- UNILATERAL A by severity: 0 MAJOR, 2 MINOR (both DEM), 1 NOTE, 3 style or unlabelled.
- UNILATERAL B by severity: 0 MAJOR, 3 MINOR (all INSP, all from the MINOR 8 bundle), 1 NOTE, 5 style.
- The only MAJOR is bilateral and demonstrated in both, so neither report has a unilateral MAJOR.
