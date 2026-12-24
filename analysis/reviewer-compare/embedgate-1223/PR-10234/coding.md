# PR 10234: blinded correspondence coding

Read: protocol.md (rules 5-7), A.md, B.md. Nothing else opened; no report's claims were re-run.
Both verdicts: APPROVE-WITH-FIXES. Neither report raises a MAJOR.
DEM = DEMONSTRATED, INSP = BY-INSPECTION. Style items carry no severity in either report.

## 1. Findings

| # | Finding | Source | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|---|
| 1 | `ties_across`/`one_point` does not follow a record chain, so a lune closed through a third vertex keeps its tie | A1 | MINOR | not raised | DEM (tied-inside-an-edge/face variant INSP) | - | UNILATERAL A |
| 2 | Rays' angle at the arm is not counted, so a kept tie's second side can run on the wrong side before the arm | A2, B5 | MINOR | NOTE | DEM | DEM | BILATERAL |
| 3 | `read_tie_off` doc and PR body sentence ("past the band on the tie's own side with the offset counted") is false | A2 | MINOR | not raised | DEM (same measurement as 2) | - | UNILATERAL A |
| 4 | Vertices that are one point only through a chain (w-u from v-w, v-u) are not read; refusal only. A adds point-key mates, in-edge/in-face ties and the incomplete disclosure | A3, B7 | MINOR | NOTE | DEM for the three-vertex case, rest INSP | INSP | BILATERAL |
| 5 | Body's reader table omits `arc_pencil` (`injective.rs:26128`) | A4 | MINOR | not raised | INSP | - | UNILATERAL A |
| 6 | Body's reader table omits the `SecondOrder` refusal on an empty tie entry (`injective.rs:23820-23827`) | B10 | not raised | NOTE | - | INSP | UNILATERAL B |
| 7 | `crates/topo/README.md:677-682` says the gate keeps only each face's run | A5, B4 | MINOR | MINOR | INSP | INSP | BILATERAL |
| 8 | Stale docs: `rest_facts.rs:27`, `carry.rs` module doc, `TiedVertex` type doc | A5 (= A style Q4) | MINOR | not raised | INSP | - | UNILATERAL A |
| 9 | Stale docs: `census/ties.rs:1-5, 41-50` | B4 | not raised | MINOR | - | INSP | UNILATERAL B |
| 10 | DESIGN [topology.tiers] calls a tie "a fact of the vertex"; may need Ev | B4 | not raised | MINOR | - | INSP | UNILATERAL B |
| 11 | Reader proofs/docs still assume one point (`tied_parted`, `held_to_ties`, `ties_between`) | B3 | not raised | MINOR | - | INSP | UNILATERAL B |
| 12 | Step 4 and `held_to_ties` decide without the gap: rims that truly cross, up to 0.9ε deep, are answered EMBEDDED; the extra concession is undisclosed | B3 | not raised | MINOR | - | DEM | UNILATERAL B |
| 13 | Point-key arm of `one_point` unguarded (mutant survives) | A6, B2 | NOTE | MINOR | DEM | DEM | BILATERAL |
| 14 | Reversed-pair test of `one_point` unguarded (mutant survives) | A6 | NOTE | not raised | DEM | - | UNILATERAL A |
| 15 | `is_none_or` to `is_some_and` at `tied_vertex.rs:756` survives (B expects it unreachable) | B2 | not raised | MINOR | - | DEM | UNILATERAL B |
| 16 | Distance row only loosely pins the counted distance (A: half survives; B: 0.6x and 1.4x survive) | A7, B1 | NOTE | MINOR | DEM | DEM | BILATERAL |
| 17 | No row offsets along the parting or the ray; the lift is along the normal only | B1 | not raised | MINOR | - | INSP | UNILATERAL B |
| 18 | `a_tie_across_a_record_moves_with_the_body` does not compare edges, `from_start` or `parting_dir` (mutants survive) | A8 | NOTE | not raised | DEM | - | UNILATERAL A |
| 19 | Must-refuse rows refuse on a cut-short budget, one of them with and without the tie; the comment's claim about the gate's budgets is not shown | B9 | not raised | NOTE | - | DEM | UNILATERAL B |
| 20 | STYLE: two notions of "one point", `one_point` and `PointTies::of_tied` | A Q1 | style | not raised | INSP | - | UNILATERAL A |
| 21 | STYLE: ties across a record sit apart from `ties`, so a reader of `ties` silently misses them (A: public `ties(vertex)`; B: parallel maps) | A Q5, B Q1 | style | style | INSP | INSP | BILATERAL |
| 22 | STYLE: `ties_across` is a second gatherer/pairer beside `tied_vertex_errors`, with its own lune rule beside `lune()` | B Q1 | not raised | style | - | INSP | UNILATERAL B |
| 23 | STYLE: always-true assert at `across_rows.rs:198` | A Q3, B Q3 | style | style | INSP | INSP | BILATERAL |
| 24 | STYLE: `ties_across` drops every refusal cause | A Q7 | style | not raised | INSP | - | UNILATERAL A |
| 25 | STYLE: "Lens and horn readers: not passed" is a narrowing with no tracker row | B Q6 | not raised | style | - | INSP | UNILATERAL B |
| 26 | STYLE: `faces_tangent...` asks the no-tie control of one pair in six | B Q3 | not raised | style | - | INSP | UNILATERAL B |
| 27 | STYLE: `Facts::of` comment justifies the filter by what no body shows | B Q2 | not raised | style | - | INSP | UNILATERAL B |
| 28 | STYLE: tracker row cites files without lines | B Q5 | not raised | style | - | INSP | UNILATERAL B |
| 29 | STYLE: `contains_key`, insert, then index (`tied_vertex.rs:763-768`) | B Q7 | not raised | style | - | INSP | UNILATERAL B |
| 30 | STYLE: the tie's `ray` is the first side's under both vertices | B Q7 | not raised | style | - | INSP | UNILATERAL B |

Notes reporting only that a claim holds (B6, B7 apart from row 4, B8; A's claims list) are not findings.

Judgement calls:
- Rows 5 and 6 are both "table incomplete" but name different omitted readers. Joined, they would be one bilateral finding (MINOR/NOTE).
- Rows 7 to 11 are split by document. Only the README is named by both.
- Row 20 is what A calls the cause of row 1. Joined, A's unilateral count drops by one.
- Row 21 joins two descriptions of one hazard; A's is about the accessor's doc, B's about the data layout.
- Row 17 carries B's "demonstrated" tag at the finding's level, but the runs described are the mutants of row 16.
- Row 11 shares B3's run with row 12; the stale text itself is by inspection.

## 2. Counts

| | Total | Bilateral | Unilateral A | Unilateral B | MAJORs |
|---|---|---|---|---|---|
| Substantive | 19 | 5 | 6 | 8 | 0 |
| Style | 11 | 2 | 2 | 7 | 0 |
| All | 30 | 7 | 8 | 15 | 0 |

MAJORs: 0 bilateral, 0 unilateral to A, 0 unilateral to B.

## 3. Divergences and contradictions

Severity divergences (4, each one step):
- Row 2, rays' angle: A MINOR, B NOTE.
- Row 4, unread pairs: A MINOR, B NOTE.
- Row 13, point-key arm: A NOTE, B MINOR.
- Row 16, distance row: A NOTE, B MINOR.

Contradictions (2):
- Doc accuracy (row 3). A: the central distance sentence is false in the PR's own control pose. B: "Body and new docs are accurate on what I checked". B's own NOTE 5 measures the same wrong-side run without tying it to the sentence.
- Must-refuse rows (row 19). A: "Controls and must-refuse rows are real". B: they refuse on a cut-short budget, and inside top-floor refuses the same with and without the tie. B ran this; A's is a ratings remark with no run cited.

Tensions, not contradictions:
- Row 12. A: the near-threshold crossings, up to 2.6ε deep, all refused. B: a crossing pose is answered EMBEDDED. The poses differ (B's is r = 0.5 inside, not near threshold). Both say no false certificate; B's rests on reading the depth as within DESIGN's ε concession, and B is unsure the sum is acceptable.
- Row 16. A: the 0.5x mutant survives, at its edge. B: the row brackets between 0.5x and 1.5x, having run 0.6x and 1.4x. They could differ only at exactly 0.5x.
- Row 18. B: "Lifetime and reader rows go red". A: three mutants survive the moves-with-the-body row. B names no such mutant.

## 4. Tally candidates

None. Rule 6(a) needs a unilateral MAJOR and neither report has one.

For the row, with no effect on the tally: A stopped topo's fast set "at your message". Whether that relaxed A's method (rule 4) cannot be told from these files. B did not run the whole fast sets either.
