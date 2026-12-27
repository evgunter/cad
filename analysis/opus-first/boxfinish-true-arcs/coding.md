# Coding of reports A and B on c0d6db2a8b9

"style" is a finding that stands only in a report's Style section, which has no severity label. Class is one of code, test-gap, contract-API, doc, claim.

| # | the defect | A | B | coding | class | demonstrated | severity divergence or note |
|---|---|---|---|---|---|---|---|
| 1 | A valid solid with a horn (two edges of a face tangent at the point) reaches `ArcsUnread::Twice`, because `Pinched::of` answers `FullTurn` for every tie; `read_point` drops the refusal silently and the corner reading stands. | MAJOR 1; also claim 2, style Q2 (comment in `Pinched::of`), style Q5 (header's *Not yet*) | MINOR 4 (headline, bullets 2 to 4); also NOTE "A horn", style Q6 (the tie) | BILATERAL | code | A yes (red row, 11 unions unnamed of 134 documents), B no (its hunt reached none) | **MAJOR against MINOR.** Both: valid solid, silent, against `[loud-failure]`, main's outcome so no regression, gap not disclosed. Only A: the union loses its names, and the names' row closes on a live defect |
| 2 | Arcs that refuse in band are passed over, so a build at plain f64, which does not read the escalation log, goes on with the corner reading that the PR calls wrong. | MINOR 4 | MINOR 4 (bullet 1) | BILATERAL | code | A no, B no | none. B has rows 1, 2 and 21 under one MINOR |
| 3 | The rule in `Pinches::crossing` that says which vertex a crossing belongs to (not minted at both) is not held by the PR's rows. | MINOR 2 (mutant: `On::Out` kept at either vertex) | MINOR 1 (mutant: `On::Inside` kept at both); also style Q3 | BILATERAL | test-gap | A yes, B yes | none. Different arms of one `match` were mutated; both survived all four rows |
| 4 | The overlap reading (`Overlap::inside`, and the turning of an opposed face's arc in `overlap_read`) is not held by the PR's rows. | MINOR 2 (two further mutants) | style Q3 (no unit row for `overlap`, among others) | BILATERAL | test-gap | A yes, B no | MINOR against style. B states the gap in general and has no surviving mutant here |
| 5 | `RunBetweenVertices` is inferred from an odd count and any arc between two vertices at the pair, without asking whether the lone record is of that face, so another defect's odd count would be reported as a limit. | MINOR 3; also style Q7 (one fact carried three ways) | MINOR 2; also style Q7 (two mechanisms name one refusal) | BILATERAL | code | A no, B no (it measured that 193 of 257 come from the fallback, not a wrong one) | none. B labels the count DEMONSTRATED and the risk likely; both say no false odd count was found |
| 6 | What the refusal names depends on operand and key order: operand A, or the first face in key order, is taken first. | MINOR 3 (bullet 2) | style Q5 (against the module doc's "None of this looks at which operand is first") | BILATERAL | contract-API | A no, B no | MINOR against style. A: may name `a`'s face for a run across `b`'s. B: contradicts the doc, "none decides", unsure |
| 7 | A ray on a face's corner is read by two sets of readers (`within`/`runs_into`/`sector_overlap`, and `place_in`/`common`), the second at first order only, so an edge that bends into the face off a bound enters for one and not for the other. | style Q1 ("matters most") | MINOR 5; also style Q1 | BILATERAL | code | A no, B no | style against MINOR. Both name `runs_into && runs_inside`. B adds the crescent that `common` drops, and `pair_codes` against `line_on` |
| 8 | `Overlap::inside` is right only for an overlap under half a turn, and the bound that ensures it is not written there. | claim 4, no severity label | MINOR 6 | BILATERAL | doc | A no, B no | unlabelled against MINOR. A says the claim holds and mentions the missing statement in passing. B adds that a later step of the decision removes the divider it rests on |
| 9 | A record is made from the corners and then filtered by the arcs at several sites, instead of being read from the arcs. | style Q7 | style Q7 (one of its three "most") | BILATERAL | code | A no, B no | none. B adds that `recl` asks `overlap` a second time for the same pair |
| 10 | The `in_band` closure that turns an `ArcInBand` into a refusal is written twice. | style Q8 | style Q1 (data copy) | BILATERAL | code | A no, B no | none |
| 11 | The PR's box row moves only a wall that touches nothing, so it cannot see a reading at the point part from its members. | style Q3 | style Q3 (a clause) | BILATERAL | test-gap | A no, B no | none. B mentions it in half a sentence |
| 12 | The follow-up's list of remaining readers that rest on one corner's span is not complete. | style Q4 (`is_substituted` not mentioned) | style Q4 (callers in `insert`, `reduce`, `edge_join`, `nary`, `solid_pairs` not swept) | BILATERAL | doc | A no, B no | the readers that the two name do not overlap; see the hard cases |
| 13 | With `b`'s corner moved by a few 1e-10 to 1e-9, a box builds and closes where a member refuses `LineMaterialUnread` or parts at `LinkRead::Wedge`. | NOTE 5 (bullet 1) | - | UNILATERAL-A | code | A yes, B - | main's. A: "by the brief's rule it would be a MAJOR if the PR caused it". B reports 0 contradictions in 76 boxes |
| 14 | With `b`'s edge turned by 0.04 ± 0.001, the box reads `EntersRead::Enters` Positive where every member reads Zero. | NOTE 5 (bullet 2) | - | UNILATERAL-A | code | A yes, B - | main's, and already on a parked row |
| 15 | Some refusals change name: 158 `NonManifoldResult` are now built and refused at rest as `ResultInvalid`. | NOTE 6 | - | UNILATERAL-A | contract-API | A yes, B - | |
| 16 | `BooleanError::SharedVertexCrossings` says "No known pose reaches it", and drawn poses reach it. | style Q4 | - | UNILATERAL-A | doc | A yes (351 on main, 102 on head), B - | |
| 17 | `BooleanError::NonManifoldResult` calls itself permanent at any tolerance, and head builds 105 operations that main refused so. | style Q4 | - | UNILATERAL-A | doc | A yes, B - | |
| 18 | `fate::place` still places a cut's end by the dropped face's corners, so `b ∩ a` and `b − a` abort on `ClassificationInvariant` ("lies in several corners of the dropped face"), with no row and no word in the body. | - | MINOR 3; also style Q4 (`fate::place` as a third reader) | UNILATERAL-B | code | A -, B yes (8 of 150) | main has it too. A's "almost all became broken invariants" is with the refusal lifted, and is another matter |
| 19 | With a third tip at the point, `b ∪ a` aborts on another invariant ("the walk order and the corner's geometry disagree on which strut holds a nested strut"), with no row. | - | MINOR 3 (second part) | UNILATERAL-B | code | A -, B yes (3) | main has it too. One finding in B with row 18 |
| 20 | The `RunBetweenVertices` refusal returns inside the loop over pairs, so a later pair's refusal in band is not reached. | - | MINOR 2 (last sentence) | UNILATERAL-B | code | A -, B no | |
| 21 | A pass can be missing from the arcs where `claims` filters its vertex's contact out of `joined`. | - | MINOR 4 (last but one bullet) | UNILATERAL-B | code | A -, B no | B: not traced, unsure |
| 22 | A pinched plane face against a cone's apex is not held to its arcs (`ray` is `None` for a fan, so `crossing` is never asked), and the module does not say so. | - | MINOR 7 | UNILATERAL-B | code | A -, B no | |
| 23 | `recl` writes one `FateCorner` for a pair whose overlap has two parts, so the second part gets none if the kept face is later divided between them. | - | NOTE, claim 4 | UNILATERAL-B | code | A -, B no | B: unsure. A's claim 4 speaks of an overlap in two parts, to say that it cannot occur |
| 24 | `ArcInBand::refusal` reports the partner's sector half-edge as the edge in band, where an end of the face's own arc, or its rays against each other, was in band. | - | style Q2/Q5 | UNILATERAL-B | contract-API | A -, B no | |
| 25 | `Unsettled::Zero` and `Contradicted`, which are decided, are turned into a refusal in band. | - | style Q2/Q5 (same bullet) | UNILATERAL-B | contract-API | A -, B no | |
| 26 | The instrument behind the body's measurement (3,782 documents) is not in the tree, so nothing retakes the numbers that the closed row rests on. | - | style Q6 | UNILATERAL-B | claim | A -, B no | A lists those documents only as not run |
| 27 | `overlap`'s error arm rebuilds which face and vertices to blame, with an `unreachable!`. | - | style Q7 | UNILATERAL-B | code | A -, B no | |
| 28 | `Pinches` is a map keyed by vertex that holds one shared value per face. | - | style Q7 (same bullet) | UNILATERAL-B | code | A -, B no | |
| 29 | `std::sync::Arc` stands beside `link::arc::Arc` in one file. | - | style Q7 (same bullet) | UNILATERAL-B | code | A -, B no | |
| 30 | `plain_reading` exists so that one caller outside `link` can call `arcs`: the reader and its user are in different modules. | - | style Q7 | UNILATERAL-B | code | A -, B no | |
| 31 | A `Frontier` coincidence is taken `AsRead`, which is moot since `recl` refuses it, and nothing says so. | - | style Q8 | UNILATERAL-B | doc | A -, B no | |

**Left out** (holds, not reached, or not run). A: claims 1, 3, 5, 7, 8 and 10, the 18 of 3,210 operations whose count differs (one traced to A's own count, two not traced), the draws not reached, the two poses not finished, "Run, and only read". B: "What I measured", the NOTEs on claim 1 (shapes not exercised), claim 3 (`On::Ends`, "not a double"), claims 7, 8 and 2, the `along-z`/`along-y` limit (`VertexReadTwice`, main too), the dead-end in-crate row, "Ran and read".

## 1. Counts

- Rows: 31
- Bilateral: 12 (rows 1 to 12)
- Unilateral to A: 5 (MAJOR 0, MINOR 0, NOTE 3, style 2)
- Unilateral to B: 14 (MAJOR 0, MINOR 5, NOTE 1, style 8)

## 2. Tally candidates

**None.** No row is both unilateral and MAJOR.

The only MAJOR of either report is row 1, raised by A and demonstrated by execution. It is bilateral: B raised it at MINOR (MINOR 4), by inspection. B saw the mechanism (a valid solid with a horn reaches `Twice`, the error is dropped silently, main's outcome stands, against `[loud-failure]`). B did not see the same consequence: it never says that the union loses its names, and says that its hunt reached no such document.

## 3. Hard cases

- Row 1: B's MINOR 4 speaks of every dropped failure. I split it into the horn (1), the band at f64 (2) and the missing pass (21), and folded both reports' doc remarks on the horn into row 1.
- Rows 3 and 4: A has one finding with three surviving mutants. I split it by rule, since B demonstrated only the crossing rule and names `overlap` only as having no unit row.
- Row 12: both say that the list of remaining readers is incomplete, but name different readers. I chose one bilateral row; read strictly it would be one style row unilateral to each.
- Row 8: A only mentions the unwritten bound inside a claim that it says holds. The rule that a mention is enough makes it bilateral.
- Rows 18 and 19 (one MINOR in B) and rows 24/25 and 27 to 29 (one style bullet each) are split, since B gives no common cause. Unsplit, B's unilateral count is 10 (MINOR 4, NOTE 1, style 5).
