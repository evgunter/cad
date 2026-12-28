# Blind coding, PR 10438: reviews A and B

Coding choices:
- protocol.md does not say that style answers count as findings, so Q1 to Q8 are not coded. Overlaps that sit only in a style answer are noted, not matched.
- A numbered finding that bundles separate defects is split, one row per defect; each part keeps its parent's severity.
- protocol.md points to `docs/DUAL-REVIEW-PROTOCOL.md` for the bilateral/unilateral and tally criteria. That file was outside this coding's reading, so the match rule used is the brief's: same defect, same place.
- "Run" means the review reports a run showing that defect; otherwise "insp.".

## Findings table

| id | finding | A | B | class | evidence |
|---|---|---|---|---|---|
| K1 | Corners tangent to rounding (step 1's unbanded sign, `injective.rs:17336`, through `present_corner`'s fallback) answer `Local` at every cell size where main refuses at once; a slow-set horn row is red and the body's "still refused at once" is false. | MAJOR (1) | — | A only | A run (cause by insp.) |
| K2 | `PLACES_ALONG` takes the far crossing first (`:17374`, `:17418`), so a readable corner stays `Declined::Here` at every size, against the text "which crossing does not matter" (`:17261`). | — | MINOR (F1) | B only | B run |
| K3 | The concession at the edge's end is up to two ε, because the fact's ε and `on_vertex`'s are never summed; the text and body say one (`:26822`, `:17489`). | — | MINOR (F2) | B only | B run |
| K4 | Tier 3's `on = of.surface` (`validate.rs:10001`) is pinned by no test, though the body says it is pinned on planes. | MINOR (2) | MINOR (F3) | both | A run, B run |
| K5 | Dropping tier 3's `owed` guard leaves the tests green. | — | MINOR (F3) | B only | B run |
| K6 | Dropping tier 3's `analytic` guard leaves the tests green. | — | MINOR (F3) | B only | B run |
| K7 | `from = start.lo().min(0.0)` (`:17456`) is guarded by no row. | MINOR (2) | MINOR (F4) | both | A run, B run |
| K8 | `across_the_line` (`:27282`) is live but not guarded by the rows meant for it. | MINOR (2) | MINOR (F4) | both | A run, B run |
| K9 | The pair arm's use of `up_to_the_vertex` (`:27292`) is guarded by no row run. | — | MINOR (F4) | B only | B run |
| K10 | Dropping `wraps` leaves the rows green. | — | MINOR (F4) | B only | B run |
| K11 | Dropping `chart_regular` leaves the rows green. | — | MINOR (F4) | B only | B run |
| K12 | Dropping the graph's reach in `y.1` leaves the rows green. | — | MINOR (F4) | B only | B run |
| K13 | The doc of `the_columns_along_the_next_edge_hold…` (`:64619`) says the row goes red if the columns before `V`'s are cut; it does not. | — | MINOR (F4) | B only | B run |
| K14 | The `two-faces-each-read-by-a-run…` tracker row (67-69) says the P0 row "closed" and that the new reading stands in `across_the_line`'s place; neither is so. | MINOR (3) | MINOR (F5) | both | insp., insp. |
| K15 | The fold-back tracker row says the old reading was "replaced". | MINOR (3) | MINOR (F5) | both | insp., insp. |
| K16 | The `a-section-edge-between-a-plane-and-a-ring…` tracker row (42-45) says a body row holds a refused pair; that row now asserts every pair embedded. | — | MINOR (F5) | B only | insp. |
| K17 | `Presented::row`'s doc (`:6151-6155`) still says the carrier arm signs a row only for a plane against a spline wall. | MINOR (3) | NOTE (F7) | both | insp., insp. |
| K18 | The comment at `:28130` (no smaller cell signed by the partner's carrier along a row) is stale. | MINOR (3) | — | A only | insp. |
| K19 | The comment at `:65667` ("none kept" on `notch_facts`) is stale. | MINOR (3) | — | A only | insp. |
| K20 | `crates/topo/README.md:1019` has no *Not yet* for edges that keep no fact. | MINOR (3) | — | A only | insp. |
| K21 | The body's "no f64 rounding is in them" is not literally so; the measured effect is immaterial. | NOTE (4) | — | A only | A run |
| K22 | Claim 2f and the body's claim 3 guard numbers no reader takes. | NOTE (5) | — | A only | insp. |
| K23 | Where the fact holds and the arm never signs, the cost is splitting to the floor; the body's "Limits" names only the no-fact case. | NOTE (6) | — | A only | A run for the refuse → split cells; the 2,016 against 127 figure is cited from the tracker |
| K24 | `:45228` says a corner past half the band out is not read; it is read at 0.999 ε and refused at 1.1 ε. | — | NOTE (F6) | B only | figures given, no run stated; not counted as demonstrated |

Near matches kept apart:
- **K1 and K2** share a consequence (`Declined::Here` at every size, `Structural` turned to `Local`, ending only at the depth floor) but differ in cause and place.
- **K18**: B touches the `unsigned_by_row` text only in style Q4.
- **K13**: A's style Q3 says no row sees a column lost at the vertex; it does not name the false doc.

Not coded as findings: A's graze mutant (A says the body discloses it), A's correction to the dispatch's claim 7 (same error as K14, in the brief), and either review's "held" or "not falsified" claims.

## Contradictions

1. **Claim 4, the concession.** A lists it as not falsified, by inspection: "the arm proves that the presented face meets the other *surface* only in the strip, so the other face's shape cannot matter." B: "The concession at the edge's end is up to two ε, not one", with a corner 1.9 ε past the cylinder returned `Certified`.
2. **A red row.** A: "One slow-set row is red on this head because of the PR." B: "No red was found that needed comparing with main." B lists slow suites as not checked, so this is a gap in coverage, not a rival result.
3. **`across_the_line`.** A: "12 of my 2,464 fixture cells lose their certificate, so it still does work." B (style Q1): "`across_the_line` may be removable."

Possible, not established:
- **Reach mutant.** A lists "reach" among the caught mutants; B lists "the graph's reach in `y.1`" as green when dropped. The reports do not show that these are the same mutant.
- **`unsigned_by_row`'s text.** A calls a sentence of it stale; B says one "survives only through the paragraph above it". The sentences quoted differ.

Both reviews agree that no crossing pair was certified and no region missed a face point. Their split counts agree on the two bodies both name (drum less ball 0.2: 637; drum or cylinder less rod: 367).

## Ratings

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 3 |

## Counts

By row of the table (24 distinct findings: A 13, B 17):

| severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 1 | 0 |
| MINOR | 5 | 3 | 10 |
| NOTE | 0 | 3 | 1 |
| MINOR in A, NOTE in B | 1 | – | – |
| **total** | **6** | **7** | **11** |

Demonstrated by a run:

| | both | unilateral | total |
|---|---|---|---|
| A | 3 | 3 (K1, K21, K23) | 6 of 13 |
| B | 3 | 9 (K2, K3, K5, K6, K9 to K13) | 12 of 17 |

The three shared ones are K4, K7 and K8. Demonstrated MAJORs: A 1 (K1, A only), B 0.

As the reviews number them, unsplit: A has 1 MAJOR, 2 MINOR, 3 NOTE; B has 5 MINOR, 2 NOTE.
