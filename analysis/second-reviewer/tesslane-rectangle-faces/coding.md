# Blind coding of reports A and B (rule 6)

Inputs read: `A.md`, `B.md`, rule 6 of `DUAL-REVIEW-PROTOCOL.md` (lines 96-118). Nothing else.
Correctness of findings is not judged; only how the two reports correspond.
"DEM" = demonstrated by execution; "INSP" = raised by inspection. Severity is as each report wrote it.

## 1. Correspondence table

| # | Issue | A | B | Coding | A dem. | B dem. | Severity divergence |
|---|---|---|---|---|---|---|---|
| 1 | Rectangle/chart faces take more triangles on the head: window read off evaluated ends, rounding dust ceiled into an extra row; "No face is greater anywhere" false | MAJOR 1 (+ Style Q6 "lift stores π/2 exactly"; claims 1, 3) | M1 MAJOR (+ Style "class note for M1"; claim 3) | BILATERAL | DEM | DEM | none. Scope differs: A also shows torus faces and gives probe totals; B shows the sphere case only and names `nu` as likely, unprobed. Cause sited differently (A: `trimmed.rs` box from polygon min/max, lift not asked; B: `chart_table.rs:479 ceil_count`) |
| 2 | Thin-lemon wedges 2 → 6 or 12 triangles at δ 3; tracker item closed while `lattice_candidates` still drops columns | MINOR 2 | — | UNILATERAL-A | DEM | — | — |
| 3 | `on_their_rows` has no row red at default ε | MINOR 3 | m5 MINOR | BILATERAL (partial) | DEM (mutant) | DEM (mutant) | none. Partial: A's MINOR 3 also says the one-row floor is unpinned in the mesh suite (A-only, and B's claim 7 says floor-off reds two football rows; A states that check was not completed). B's m5 also says the PR's account of what `on_their_rows` fixes is wrong (B-only; A holds claim 12, B marks it CORRECTED) |
| 4 | `walk::overused_identified_edge_in` lost its only row; doc still says a row pins it | MINOR 4 | m2 MINOR | BILATERAL | INSP | INSP | none |
| 5 | `on_their_rows` is a mesh-side second place for a joint's chart point, against DESIGN `[one-way.places]` | MINOR 5 (+ Style Q1 "fix mints the defect it closes"; claim 1 falsified in part) | — (names it only as a PR-reported deviation, "justified"; claim 1 HELD, "a loop's place has one source") | UNILATERAL-A | INSP | — | — |
| 6 | Census instrument: `compare.py` joins on base keys only; base rows with no after row absent from the PR's table; after-only rows never compared | MINOR 6 | m1 MINOR | BILATERAL | DEM | DEM | none. Counts differ (A: 1,248 sweep rows; B: 37 base faces, 130 after-only). A-only sub-parts: first-wins key collisions, step-import/pncad/wild bodies outside |
| 7 | `the_ball_face_beside_a_slit_meshes_as_the_whole_sphere` retired with no port | MINOR 7 | S7 style | BILATERAL | INSP | INSP | MINOR vs style |
| 8 | Time: PR totals hide a 1.2–1.6× per-body cost on doubly curved faces | NOTE 8 (claim 9 CORRECTED) | — (claim 9 HELD; measures +10–15% on its own probe and calls it consistent) | UNILATERAL-A | DEM (measured) | — | — |
| 9 | "Fewer" far wider than the PR's 7 torus faces (195 faces in probe) | NOTE 9 | — | UNILATERAL-A | DEM (measured; cause unverified) | — | — |
| 10 | `walkable` decides the walk's shape, `walk_face` re-derives it and `unreachable!`s on disagreement | Style Q1 | S1 | BILATERAL | INSP | INSP | none |
| 11 | Two spellings of "straight side": `straight_row` (lift form) vs `carried_by_a_line` (carrier kind) in the lattice arm | Style Q1 (+ SILENT deviation) | — | UNILATERAL-A | INSP | — | — |
| 12 | `walkable` doc: apex-undecided face "takes the lattice", but `Err(_) => Ok(false)` arm looks dead | Style Q4 | — | UNILATERAL-A | INSP | — | — |
| 13 | `walkable` doc: face passing through the apex "takes the lattice", but code walks it, unguarded by `singular_row_shape` | — | S6 | UNILATERAL-B | — | INSP | — |
| 14 | `tessellate`'s `# Errors` still lists the retired iso-domain refusal | Style Q5 | — | UNILATERAL-A | INSP | — | — |
| 15 | `chart_table.rs` header says the table states the pole guard; code is `trimmed::repeat_columns` / `on_one_meridian` | Style Q5 | S3 | BILATERAL | INSP | INSP | none |
| 16 | topo `lift_agreement_rows.rs:237` still names `mesh::walk`'s `unwrap_tie` as the pinned exception | Style Q4 | m3 MINOR | BILATERAL | INSP | INSP | style vs MINOR |
| 17 | Stale prose about the retired walk/curved lane in tests and other crates (class) | Style Q4 | S5 | BILATERAL (partial) | INSP | INSP | none. File lists overlap only at `mesh/tests/all.rs:215`; A lists geom-brep, sweep, step-import; B lists mesh `tests/*probes*.rs` headers |
| 18 | `pub mod walk` exports nothing public | Style Q7 | S10 | BILATERAL | INSP | INSP | none (A sure, B unsure) |
| 19 | Two names for the one lane ("trimmed" / "chart") | Style Q1 | S2 | BILATERAL | INSP | INSP | none. A-only sub-part: "the walk" used in two senses |
| 20 | Dispatch types (`Routes`/`Routed`/`Lane`…) carry a two-valued choice | Style Q7 | rubric remark only (no listed finding) | BILATERAL (partial) | INSP | INSP | style vs unlabelled. A-only sub-part: `TessellateError::write`'s `_at` unread |
| 21 | `read_domain` is a one-line forward to `trimmed::face_domain` | — | S8 | UNILATERAL-B | — | INSP | — |
| 22 | `the_one_slit_band` dropped its participation assert | Style Q3 | — | UNILATERAL-A | INSP | — | — |
| 23 | `.config/nextest.toml` recorded times stale | Style Q2 (K-stream row, 1.63 s vs 0.39 s) | S12 (`the_whole_frustum…`, 6.23 s vs 0.6 s) | BILATERAL (partial) | INSP | INSP | none. Same file and class, different rows |
| 24 | Retired refusal-text row; one-rim cylinder face now refuses `OuterOpen` whose text sends the caller to a seam | — | m4 MINOR | UNILATERAL-B | — | INSP | — |
| 25 | `sizing.rs:727-729` chord-pass premise changed by this unit | — | S4 | UNILATERAL-B | — | INSP | — |
| 26 | topo `props.rs:6368` "Public for the consumers…" now only tests; `loop_edges` not in the stranded-API item | — | S9 | UNILATERAL-B | — | INSP | — |
| 27 | Census `final` commit id differs between README and PR body; evidence has no stable reference | — | S11 (also stated inside m1) | UNILATERAL-B | — | INSP | — |
| 28 | At 2δ the strutted cap meshed on base and refuses now; PR says only "was Triangulation" | — | NOTE (in claim 15) | UNILATERAL-B | — | DEM (run on base and head) | — |

Claim verdicts of "falsified"/"corrected" all map to a line above: A claims 1 → #1, #5; 3 → #1; 9 → #8; 11 → #17, #18.
B claims 3 → #1, #6; 12 → #3.

## 2. Tally candidates

None. The only MAJOR in each report is issue #1, which is BILATERAL, so criterion (a) fails for every issue.

## 3. Unilateral MINORs each way

A only:
- #2 thin-lemon wedges take more triangles at δ 3 (DEM; code).
- #5 `on_their_rows` as a second place against `[one-way.places]` (INSP; contract).
- Sub-part of #3, not counted as its own issue: the one-row floor unpinned in the mesh suite (DEM by surviving mutant, check declared incomplete; B reports the floor pinned).

B only:
- #24 `OuterOpen` refusal text after the retired refusal-text row (INSP; doc/test-gap).
- Sub-part of #3, not counted as its own issue: the PR's account of what `on_their_rows` fixes is wrong (DEM by mutant; claim-only).

MINOR on one side, style on the other (bilateral, not unilateral): #7 (A MINOR), #16 (B MINOR).

## 4. Counts

- Bilateral issues: 13 (#1, 3, 4, 6, 7, 10, 15, 16, 17, 18, 19, 20, 23). Of these, 5 are partial (#3, 17, 20, 23 and, in scope only, #1).
- Unilateral-A: MAJOR 0, MINOR 2 (#2, #5), NOTE 2 (#8, #9), style 4 (#11, #12, #14, #22). Total 8.
- Unilateral-B: MAJOR 0, MINOR 1 (#24), NOTE 1 (#28), style 5 (#13, #21, #25, #26, #27). Total 7.
- Severity divergences on bilateral issues: 2 (#7 MINOR/style, #16 style/MINOR), plus #20 where B's side is a rubric remark.

## 5. Verdicts and rubric

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| Idiom and structure | 4 | 3 |
| Test quality | 3 | 3 |
| Doc and comment honesty | 3 | 3 |

## 6. Coder's notes

- #3: coded bilateral on `on_their_rows` only; the floor sub-part is A-only and contradicted by B, and could be split into a third unilateral-A MINOR.
- #3: A's own text says a worker was killed before two mutant runs completed; relevant to criterion (e), which is not mine to judge.
- #5: B mentions `on_their_rows` being outside the item but calls it justified and holds claim 1; coded UNILATERAL-A because B never raises the second-place defect.
- #8: B measured a slowdown too but held the claim; coded UNILATERAL-A because B raises no finding.
- #12 / #13: both fault `walkable`'s doc on apex faces taking the lattice, but cite different sentences and different code facts; coded as two unilateral style issues, could be one bilateral.
- #17: coded bilateral as a class though only one file is common to both lists.
- #20: B's side is a rubric sentence, not a listed finding; coded bilateral because rule 6 says "mentioned at any severity".
- #23: same file, different rows; coded bilateral as a class, could be two unilateral style issues.
- #25: B's S4 could be folded into #17 as stale prose; kept separate because it is a changed premise, not retired-walk prose.
- #27: also appears inside B's m1; kept separate from #6 because it is a document mismatch, not the join defect.
