# Blind coding of PR 10179 (A/B)

- A/B byte: **161** (`/dev/urandom`, drawn 2026-12-23T23:38:51Z). The mapping of A/B to R1/R2 is kept apart from the coder and is written in the row.
- Coder: a Fable subagent, which was shown `A.md` and `B.md` only, against `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7.
- Both reports were condensed equally from the reviewers' full reports by the orchestrator, keeping every finding, severity, mark and figure.

## Headline (the coder's)

- **Tally: 0.** Neither review raised a MAJOR, so rule 6(a) admits nothing.
- **Bilateral: 7 firm, 1 probable, 3 possible.** Three of the firm ones are MINOR in both:
  - the quadrature certificate, which no test pins;
  - the avoidable interval area widening;
  - `cone_foot`'s f64 claim near π/2.
- **Unilateral MINORs:**
  - A-only, 1: the `ellipse_near` `/sin α` exception, unscheduled (by inspection, doc/claim).
  - B-only, 1 whole finding plus 5 sub-parts:
    - the whole finding: the two ellipse readings enclose different reals, and the oracle fails 4 of 780 faces (demonstrated, code and test-gap);
    - the sub-parts are doc/claim-only: the body's explanation of the widening, and three or four stale-text items.
- **Severity divergence:** the stale spec text (`GERM-CONE-SECTOR-SPEC.md:302-304`) is a NOTE in A and a MINOR in B. The area widening is BY-INSPECTION in A and DEMONSTRATED in B.
- **Fair pair:** each review stopped one long battery of its own, and the coder judges neither a truncation under 6(e). B reports one other process's command line seen and not used.

The coder's full table follows.

## 1. Findings, deduplicated by underlying defect (the coder's)

Marks: DEM = DEMONSTRATED, INSP = BY-INSPECTION. A NOTE or style item that the report leaves unmarked is coded "unmarked".

### Bilateral

| # | Defect | A | B | Class | Divergence |
|---|---|---|---|---|---|
| 1 | Quadrature certificate pinned by no test (`LEFT_OUT`, `left_out()` on the bend, loosened `proved`; `Interval::left_out` → 0 red only in geom-core's row) | MINOR-1, DEM | MINOR-3, DEM | test-gap | none (A adds a surviving `REACH = 1.0`) |
| 2 | Interval area widens near the apex: every slant is read past the anchor's enclosure | MINOR-2, INSP (widths measured) | MINOR-4, DEM | code (precision) | mark only |
| 3 | `Real::cone_foot`'s f64 accuracy claim false near a right angle; the enclosure holds | MINOR-4, DEM | MINOR-2, DEM | doc/claim (contract-API arguable) | none |
| 4 | The oracle is the same derivation as the code | NOTE-1 | N2 | test-gap | none |
| 5 | The brief's `.bound` does not exist at this head | NOTE-6 (part) | N4 | doc/claim | none |
| 6 | Stale text at `docs/GERM-CONE-SECTOR-SPEC.md:302-304` | NOTE-5 (part) | MINOR-5 (part), INSP | doc/claim | **NOTE vs MINOR** |
| 7 | `R ≤ 1.6` premise of the sinh/cosh bounds held only by a comment or another module | S2 | S3 (part of S2) | code (fragile invariant) | none |
| 8 | Probable: the f64 area on steep or needle placed cuts misses far more than the headline figure; enclosures hold | NOTE-2, measured | N3, measured | doc/claim | B ties it to the body's claim |

Possible matches, unconfirmed and so counted unilateral:
- Both arms of a switch evaluated (A S4, B S8): perhaps different switches.
- Stale test comments (A NOTE-5, B MINOR-5's `props_cone_vector_area.rs:933-935`).
- Duplicated closures (A S1, B S9).

### Unilateral, A-only

| Defect | Severity and mark | Class |
|---|---|---|
| `ellipse_near`'s `/sin α`: no tracker row, no *Not yet* | MINOR-3, INSP | doc/claim |
| The doc's condition for where the quadrature stops is loose | NOTE-3, measured | doc/claim |
| `cone_foot` uses `\|h\|`, `cone_shape`'s `d` uses signed `h` | NOTE-4, INSP | code |
| `Posed` 10–14 collides with the sphere lane's 10 | NOTE-6 (part) | code (coordination) |
| Stale spiricarm row | NOTE-5 (part) | doc/claim |
| `turn_less_sine` and `pick` copy the cylinder's closures | S1 | code (style) |
| Width guards set only an upper bound | S3 | test-gap (style) |
| Far form evaluated where near is chosen | S4 | code (style) |
| Before/after tables have no register | S5 | doc/claim |

### Unilateral, B-only

| Defect | Severity and mark | Class |
|---|---|---|
| The two ellipse readings enclose different reals on a placed steep cone; the oracle fails its own containment on 4 of 780 faces | MINOR-1, DEM | code, with a test-gap in the oracle |
| The body's reason for the widening is not the cause | MINOR-4 (part), DEM | doc/claim |
| Stale `curved.rs:2226` | MINOR-5 (part), INSP | doc/claim |
| `cone_shape.rs:411` "2⁻⁵⁴" off by two | MINOR-5 (part), INSP | doc/claim |
| "closed form" names | MINOR-5 (part), INSP | doc/claim |
| `props_cone_vector_area.rs:933-935` tolerance comment | MINOR-5 (part), INSP | doc/claim |
| `cone_foot`'s Interval exact path reached by no cone face | N1, DEM | test-gap |
| `per_loop` areas and side decision still read `axial / sin α` | N5, INSP | code and claim |
| 200 of 1,080 extreme probes refused by existing premises, not checked against main | N6 | test-gap |
| `exact.rs:640-665` copies `axis_foot`; seven-file door pattern | S1 | code (style) |
| `LEFT_OUT` hard-codes `REACH`'s 4 and `PIECES = 8` | S2 | code (style) |
| `edges.zip(turns.edges)` positional pairing | S4 | code (style) |
| Drafted revolve's τ 1e-5 allowance 1.8e-10 against 1.5e-13 | S5 | test-gap (style) |
| Width guards copied by hand; no workflow runs the oracle | S6 | test-gap (style) |
| Foot row's 8ε slack | S7 | test-gap (style) |
| Both arms of the steep/flat select evaluated | S8 | code (style) |
| `frame()` bypasses `reference()`; `(pt, arr)` closure twice | S9 | test-gap and code (style) |
| `props_cone_vector_area.rs` title | S10 | doc/claim |

A MINOR-3 and B N5 are kin (leftover divisions by `sin α`) at different sites, and are kept apart.

## 2. The tally

**None.** Every finding fails rule 6(a): neither review raised a MAJOR. The nearest candidate is B MINOR-1 (unilateral, code, demonstrated, counted once), but it was raised as a MINOR.

## 3. Claim verdicts and rubric (as each report gives them)

| Claim | A | B |
|---|---|---|
| C1 | held | held |
| C2 | held for soundness; widening avoidable | held, with MINOR-1 and MINOR-4 |
| C3 | held except f64 accuracy near a right angle | partly broken |
| C4 | held | held |
| C5 | held but for `ellipse_near` | held (N5 aside) |
| C6 | held | held |
| C7 | partly broken | mostly held |
| C8 | held as far as run | held as far as run |
| C9 | mostly held | partly |

| Rubric | A | B |
|---|---|---|
| Idiom and structure | 3 | 4 |
| Test quality | 3 | 3 |
| Doc and comment honesty | 4 | 3 |
