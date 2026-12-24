X = review B (R2), Y = review A (R1).

# Correspondence of X and Y

Both reports were read in full, and nothing else. Neither gives its author away. "None" as a severity means the item was raised in a claim, scope or style section with no label.

## 1. Bilateral findings

| # | Defect | X | Y | Match | Class | Evidence |
|---|---|---|---|---|---|---|
| B1 | No `topo` row holds the readers' `Over` answers (`runs_into`, `sector_overlap`, `meets`, `fate`, `slit`) | m2 MINOR, style ★ Q3 | N2 MINOR, style ★ Q3 | Full on `Over`. Y adds `OneBound` in `runs_into`, `Along` in `slit` and `Along` in the census cones | test-gap | DEM both |
| B2 | Live docs and tracker rows cite deleted names | m4 MINOR, style Q4 | N5 MINOR, style ★ Q4 | Partial. Shared: `K-REPORT.md:4098` and the `censusread` row. X only: the `boxfinish` row and `lever:53`. Y only: `predicate-dimension-audit.md:355-373`, the `restfront` row and the `splice` row | doc | INSP both (X by grep) |
| B3 | `corner-far-wide`, the `short` guard and `most`'s refusal cannot be reached | n1 NOTE | claim 14, style ★ Q2 "sure"; none | Full | code (dead arm) and doc | X DEM (mutant survives) plus argument; Y by argument |
| B4 | `corner_holds` returns at the first bound, so an edge along both reports `First` | Scope section; none | N7 NOTE | Full. Y adds that the `Holds` doc omits it | contract/API | INSP both |
| B5 | `Corner::holds_direction` (`star/corner.rs:100`) makes a straight run of a questionable length | Deviations, "unsure"; none | style Q1 "likely"; none | Partial. X: departs from the specification. Y: duplicates `bound_run` with a different length | contract/API | INSP both |
| B6 | `corner_shape` / `close_shape` build the spike's refusal by hand | style Q7 "likely"; none | style Q1 "likely"; none | Partial. X: needless `arm` and cosine work only to build a refusal. Y: the construction is duplicated | code | INSP both |

## 2. Partial matches that could change the tally

- **Y M1 against X n3.** Both concern cusped or tangent corners that the base refused as `Corner(Straight)` and the head refuses otherwise.
  - Decision: **not a match**. X lists four other refusals and "no regression", and mentions neither the 180° pieces, nor `close_shape`'s single cut, nor `ClassificationInvariant`.
  - Other reading: the same poses and symptom family make it a weak partial match, and Y's candidates fall by one.
- **Y M2 against X's style Q5 and m3.** X says `Unread::Direction` carries several meanings, and that the hosted gate ran nothing.
  - Decision: **not a match**. X never mentions the red `fan_mev` row or an extra tier 3 finding. I judge the other reading too weak to widen the range.
- **Y M3 against X n4 and claim 1.** X says it did not time the oblique cuts and did not test curved faces.
  - Decision: **not a match**. A stated gap in coverage is not the defect. No other reading is tenable.

B2, B5 and B6 cannot change the tally, since none is MAJOR on either side.

Partial overlaps with no effect on the tally:
- X's style Q1 (`OneBound` is one fact twice) and Y N4 (`OneBound` refusals are not listed) are kept separate.
- X's Q5 (`Direction` overloaded) and Y's remark that `Budget` is overloaded are kept separate, as they concern different variants.
- Y N6 (the body omits the gain) and X's remark that the gain is small are kept separate. See section 4.

## 3. Unilateral findings

### X only (13)

| Finding | Severity | Class | Evidence |
|---|---|---|---|
| m1: the osculating pinch's `Budget` pin is vacuous (`.all` on an empty list); includes style ★ Q3 and claim 13 | MINOR | test-gap | DEM |
| m3: the hosted gate ran nothing on the draft head | MINOR | claim-only (process) | INSP |
| n2: `apart` without its halving survives the author's 104 rows | NOTE | test-gap | DEM |
| n3: a body with a kiss still cannot be cut; includes the refusals at margin exactly 0.0 | NOTE | code | DEM |
| ★ `the_order_read_is_the_edges_order` is a varying-seed search with two floors, and slow-listed | none, sure | test-gap | INSP |
| `an_edge_in_band_of_a_bound_is_refused` accepts two opposite outcomes | none, unsure | test-gap | INSP |
| `Holds::OneBound` and `Unread::OneBound` are one fact twice | none, likely | contract/API | INSP |
| Two ways to state a corner (`Corner`, or a bare array) | none, likely | contract/API | INSP |
| The 60° seam is read from two sources and could refuse at the last bit | none, unsure | code | INSP |
| `Unread::Direction` carries four meanings (also claim 10) | none, likely | contract/API | INSP |
| `turn` recomputes headings and cosine that `edge_side` dropped | none, likely | code | INSP |
| The `SHARES = 1 << 50` comment is untrue at a kilometre and ε 1e-12 | none, unsure | doc | INSP |
| Measurements in the text (796 → 84, 0.3 s, 49,000) with nothing that goes red | none, likely | doc | INSP |

### Y only (24)

| Finding | Severity | Class | Evidence |
|---|---|---|---|
| M1: a cusp's outside is cut into two exact half turns, giving a false `ClassificationInvariant`; includes style on `fate.rs:508` and `sector_shape.rs:66`, and claim 5 | MAJOR | code | DEM |
| M2: the `fan_mev` row in `topo` is green on the base and red on the head | MAJOR | code | DEM |
| M3: two gentle oblique shaft cuts refuse `Budget` in about half of pairs, and the body and tracker say otherwise; includes style ★ Q5 and the overloaded `Budget` | MAJOR | code | DEM |
| N1: a departure is answered up to nearly 2ε off the other way (the end's height is left out) | MINOR | code | DEM |
| N3: `face_at` calls `Body::face_surface`, so a gate row gains a stray | MINOR | code | DEM |
| N4: `OneBound` refusals are missing from "What refuses now" | MINOR | claim-only | INSP |
| N6: the body omits several hundred bodies that now build | NOTE | claim-only | DEM |
| N8: `unproved_bend` lets `On` stand for an unread curve | NOTE | code | INSP |
| `beside-the-foot`: a pose catches a fault the PR calls uncaught | none | test-gap | DEM |
| `over-not-at-foot`: likewise | none | test-gap | DEM |
| `range`'s `ahead` check (`edge.rs:1338`) is held by no row | none | test-gap | DEM |
| Some splits now fail as `Join(..)`, where the refusal named a corner | none | contract/API | DEM |
| `three_pieces_near_tied_…` is red on the clean head at one seed | none | test-gap | DEM |
| Nothing outside the crate shows which pair of a corner refused | none | contract/API | INSP |
| The row on the unread `decide_across_served` does not say it goes | none | doc | INSP |
| `clear`'s `one_sided` can only read Zero (`edge.rs:1563`, claim 14) | none, likely | code | INSP |
| Two `one_sided` functions with one role, refusing differently | none, likely | code | INSP |
| `sector_holds` keeps `within_signs` as a second reading | none, likely | code | INSP |
| `wedge_holds_named` / `WedgeNames` serve one production caller | none, sure | code | INSP |
| Wrong paths cited for `corner_holds` and `edge_side` | none, sure | doc | INSP |
| `carrier_distance.rs:1152`: the "steers … decides nothing" comment | none, unsure | doc | INSP |
| Edited lines not re-wrapped (six places) | none, sure | doc | INSP |
| `sectors.rs:5670`: the doc leaves the reader to find the code | none, unsure | doc | INSP |
| Module docs too long, with bounds derived at each function | none, likely | doc | INSP |

Not counted, because no defect of the change is asserted:
- X n4 (time; compared in section 4).
- X's union touching along a line that fails tier 3′ on both heads.
- Y's nine corners that refuse only at `Interval`.

## 4. Contradictions on fact

1. **The osculating pinch row (claim 13).** X: broken, the pin is vacuous (DEM). Y: "Not broken", and the pinch at 1e-12 "has a true reason in the body". Y does not address the empty list.
2. **Module docs.** X: "the module docs match the code". Y: `sector_shape.rs:66` promises pieces "each < 180°" and `:734` breaks it.
3. **Size of the gain.** X: small, 12 of 240 kiss ops and one of 35 second-level pairs. Y: 453 to 526 results per ε go from refused to right. The pose sets differ, so both can be true.
4. **`sector_overlap`'s last rung.** X: survives 4,662 fast rows without `Over`. Y N2: `Over` read as nothing there survives too. Y claim 14 lists "`sector_overlap`'s last rung" as caught. Y's two statements conflict unless they are different faults, which Y does not say.
5. **Slowest planar corner, unoptimised.** X: 0.019 s (lines, circles, ellipses). Y: 0.55 s (four cores loaded, splines included). The conditions differ.
6. **Refusals on planar corners.** X: none in 49,092, with about 3% skipped as in-band. Y: 1 to 5%, with splines and near-tie tilts. The pose sets differ.
7. **How many readings the one replaces.** X: seven. Y: five.

## 5. Counts

| | X | Y |
|---|---|---|
| Bilateral | 6 (3 full, 3 partial) | same 6 |
| Unilateral | 13 | 24 |
| of those, MAJOR | 0 | 3 |
| **Tally candidates** | **0** (no range: X raised no MAJOR) | **3** (M1, M2, M3); range **2 to 3** |

- The low end of Y's range takes M1 as a partial match with X n3.
- M2 is classed as code because the head adds a finding. If the row should move instead it is a test matter, and it remains a candidate if that is classed as test-gap.
- The unilateral totals depend on how unlabelled style and claim remarks are split. The MAJOR and candidate counts do not.
