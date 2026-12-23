# Correspondence coding, PR 10175, frozen commit ce410eaf0e

Coded blind from A.md and B.md under protocol rules 5 to 7. Verdicts agree in label (both APPROVE-WITH-FIXES) but not in weight: A raises no MAJOR, B raises one. Items marked (checked) were compared against the code at the commit by reading; nothing was built or run. "Style" means the report listed the item in its style section with no severity. `tied_faces.rs` and `injective.rs` are under `crates/topo/src/`.

## Findings

| # | Finding | Held by | Severity, confidence: A | Severity, confidence: B | Basis | Divergence |
|---|---|---|---|---|---|---|
| 1 | `middle` returns a decided mixed value when the first rim reads Zero, without asking `least()`, so a one-signed form is refused as `Cross` (`tied_faces.rs:628`) (checked) | **Bilateral** (A MINOR 1, B MINOR 2) | MINOR, sure | MINOR, sure | Demonstrated by both, on the reader | None in severity. A adds that the answer depends on rim order; B gives a form family and random-run counts. Both say the input is refused either way |
| 2 | An open rim's Zero is read on the rim's tangent ray; the edge's bend is never read, so the stated bound ("the most the wrong side could reach along it is within ε") is not what is computed (`tied_faces.rs:19-24`, `:552`) (checked) | **Bilateral** (A MINOR 3, B MINOR 3) | MINOR, sure of the reading, likely on consequence | MINOR, sure | Demonstrated in part by both: A a corner scan of `vertex_pencil`, B the reader plus 16 `arc_pencil` runs; the overshoot itself is computed by formula | None in severity. **Size differs:** A 250 ε at 1 cm; B 6.4 cm, faces that really cross and that tier 3 passes. Both found no wrong certificate. A adds a face reaching past a short rim's end |
| 3 | The tangent-plane test (`tied_faces_plane`, `tied_faces.rs:382`) can be dropped and no intended row goes red | **Bilateral** (A MINOR 5, B MINOR 5) | MINOR | MINOR, sure | Demonstrated by both (surviving mutant) | **Fact:** B says no row goes red; A ran a wider set and three slit rows in `topo::all` do, incidentally. B did not run that set |
| 4 | The residual over the tried edge in `vertex_pencil` (`within_the_pencil`, `injective.rs:25163`) is caught only at ε 1e-6 | **Bilateral** (A MINOR 5, B MINOR 5) | MINOR, marked as disclosed | MINOR, marked as disclosed | Demonstrated by both at default ε; B also at 1e-6 | None |
| 5 | The `deep` closure and its `held_apart` guard are written twice (`injective.rs:25003`, `:25167`) (checked) | **Bilateral** (A style Q1, B style Q1) | Style, sure | Style, likely, matters most | Inspection, both | Weight. B extends it to the whole parallel sequence of `arc_pencil` and `vertex_pencil` |
| 6 | `TiedFaces::arm()` is public with no production reader | **Bilateral** (A style Q7, B style Q7) | Style, likely | Style, likely | Inspection, both | A adds `sides()`, whose one reader is a test (checked, `tier3_tests.rs:2096`); B adds that a fact called "never a size" should not carry one |
| 7 | `Narrow` refuses two faces that part. A Zero inside the sector is read at `arm` alone, and `arm` is the least extent of all four corner edges, including ones that bound no part of the sector (`tied_faces.rs:370`, `:522`, `:622-637`). A short edge elsewhere at the vertex turns a kept `Positive` into a refusal (checked) | **Unilateral B** (MAJOR 1) | - (contradicted in general terms, see below) | MAJOR, likely | Demonstrated on `Sector::read`; not on a body | A states "no new refusal of a valid body" |
| 8 | "The question, finding none, refuses there and names the vertex" is untrue at a node shared alone: `vertex_pencil` returns `None` with no fact and the walk goes on (`injective.rs:25118`) (checked) | **Unilateral B** (MINOR 4) | - (see unsure pairings) | MINOR, sure | Inspection | A repeats the disputed premise in its MINOR 2 |
| 9 | `one_pencil` over the corner in `vertex_pencil` (`injective.rs:25162`), the bound the proof rests on, has no row that goes red at any of three ε | **Unilateral B** (MINOR 5) | - | MINOR, sure | Demonstrated (surviving mutant) | - |
| 10 | `arm` read from above instead of below: no row goes red | **Unilateral B** (MINOR 5) | - | MINOR, sure | Demonstrated (surviving mutant) | - |
| 11 | The reason given for the narrowing applies equally to two short open rims with no crease, still refused `Narrow`; the body should say so | **Unilateral B** (NOTE 6) | - (see unsure pairings) | NOTE | Inspection | - |
| 12 | Only the pencils hold their side to tier 3's; earlier separators in `first_order` certify without looking at the fact, so the text is broader than the code | **Unilateral B** (NOTE 7) | - | NOTE | Inspection | - |
| 13 | `Tie`/`TiedVertex` and `TiedPair`/`TiedFaces` are parallel fact families, each with its own graft, turn and mirror code | **Unilateral B** (style Q1) | - | Style, unsure | Inspection | - |
| 14 | `tied_vertex_errors` also runs all of `tied_faces_errors` as its last line; its name does not say so (checked) | **Unilateral B** (style Q5) | - | Style, sure | Inspection | - |
| 15 | `WedgeForm::least` is documented as the form's extreme but is its value at the turning direction of the unnormalised form | **Unilateral B** (style Q2) | - | Style, unsure | Inspection | - |
| 16 | Tier 3 keeps no fact and refuses nothing for an in-band pair, where DESIGN `[topology.tiers]` says it refuses what it cannot read; not marked *Not yet* and not disclosed (checked: both texts read as quoted) | **Unilateral A** (MINOR 2) | MINOR, sure | - (see unsure pairings) | Inspection | - |
| 17 | The PR body undercounts changed rows: `node_probe_rows.rs:158` drops every `TiedFacesUnparted{Cross}`, no count or vertex pinned (checked for the row) | **Unilateral A** (MINOR 4) | MINOR, sure | - | Inspection | B says the re-aimed rows "hold what they claim"; it does not address this row |
| 18 | No row has two edges on one open rim, so the "longer of two" (`tied_faces.rs:551`) is unguarded | **Unilateral A** (MINOR 5) | MINOR | - | Demonstrated (surviving mutant) | - |
| 19 | `deep(a) && deep(b)` (`injective.rs:25173`): asking one edge passes every row | **Unilateral A** (MINOR 5) | MINOR | - | Demonstrated (surviving mutant) | - |
| 20 | `held_apart` is a size taken from tier 3, so claim 2 (only a sign is taken) is true only in a limited sense | **Unilateral A** (NOTE 6) | NOTE, sure | - (see unsure pairings) | Demonstrated | - |
| 21 | A crease's side with an in-band slope can stand against a decided interior; the question would then answer `TurnContradicted`, whose text is untrue there | **Unilateral A** (NOTE 7) | NOTE, unsure it is reachable | - | Demonstrated on random forms only | - |
| 22 | Dispatch correction: PR 9909's ruling is not in `docs/DESIGN.md` | **Unilateral A** (NOTE 8) | NOTE | - | Inspection | - |
| 23 | The narrowing is a design choice against the ruling and likely needs Ev's word; the title has no `[ev]` | **Unilateral A** (NOTE 9) | NOTE, likely | - | Inspection | B treats the narrowing as something to state correctly, never as needing sign-off |
| 24 | `Corner::place` is a second reader of a direction inside a corner, beside two in `validate.rs` | **Unilateral A** (style Q1) | Style, likely, matters most | - | Inspection | - |
| 25 | `corner_edges` repeats `one_arc_node`'s `at_v` filter | **Unilateral A** (style Q1) | Style, sure | - | Inspection | - |
| 26 | Convex to Negative is restated in the `NodeWalls::ask` fixture; only the lens body row checks it independently | **Unilateral A** (style Q1/Q3) | Style, sure | - | Inspection | - |
| 27 | `recourse_roster.rs:551` still lists `TIED_VERTEX_NORMAL`, which the PR deletes (checked: the only occurrence left) | **Unilateral A** (style Q4) | Style, sure | - | Inspection | - |
| 28 | `Blank`'s doc says a decided crossing outweighs it in `one_side`; a blank read first returns `None` first (checked, `tied_faces.rs:83-87`, `:265-268`) | **Unilateral A** (style Q2/Q5) | Style, sure | - | Inspection | - |
| 29 | `TiedFaces`' doc says the second stands off in every direction of the sector; beside a crease the wedge is not read (checked, `tied_faces.rs:490`) | **Unilateral A** (style Q5) | Style, likely | - | Inspection | - |
| 30 | `TiedFacesRefused`'s non-carriage paragraph copies `TieRefused`'s | **Unilateral A** (style Q2) | Style, sure | - | Inspection | - |
| 31 | A reflex sector beside a crease, and a crease closing at order two, keep no fact and have no tracker row | **Unilateral A** (style Q6) | Style, unsure | - | Inspection | - |
| 32 | An unparted pair is refused once per sector with identical payloads (checked, `tied_faces.rs:326-335`) | **Unilateral A** (style Q7) | Style, likely | - | Inspection | - |
| 33 | The mirror and graft row uses the lens only, so a Zero or Decided rim is never moved | **Unilateral A** (style Q3) | Style, sure | - (B lists "beyond the existing lens row" as not checked) | Inspection | - |

## Contradictions of fact

**Can a new refusal fall on a valid body? Yes, they contradict each other.**

- A, in its verdict: "no new refusal of a valid body". B, in its verdict: "One new refusal can fall on a pair that was not read as wrong" (row 7).
- (checked) The code supports B's mechanism on the reader. With rims decided and the mixed value decided against them, `middle` returns the sign of `least()` at `arm` only; a Zero there becomes `Inner(Zero)`, and `one_side` answers `Narrow` when no crease is present. `arm` is the least over all four corner edges (`:370`). By hand, a quarter-turn form with rims 100/m and 10/m and about 0.1/m at its least gives a sagitta of 5e-10 m at arm 0.1 mm, inside the default zero, and 5e-8 m at 1 mm. That is a refusal and a kept side for the same surfaces, as B reports.
- What stays open: B built no body ("likely"), and A's statement is a "found none", not a proof. A does not list a short edge outside the sector among what it tried. A's own row 1 likewise has a positive definite form refused, which A counts as refused rightly in outcome and wrongly in name.
- Whether such a body counts as *valid* is a design reading, not a fact settled here. `Narrow`'s own doc says "over its edge or the sector's arm", so the reading at the arm is documented; the user-facing sentence ("stay within the tolerance of each other") is untrue of B's input, whose faces part by 5 cm over the rims.
- B's NOTE 6 (row 11) is a second case, two short open rims, that B says the ratified text allows.

Lesser conflicts:

- **What the question does with no fact.** A: "Only the embedding question refuses". B: at a node shared alone it does not refuse there or name the vertex. (checked) B is right about `vertex_pencil`. The two are compatible if A means only that the pair is not certified in the end.
- **Whether every `Cross` is two-signed.** A: every `Cross` in about 26,000 uncreased sectors was. B: 21 in 60,000 pairs were not in its samples. Different samples, and both reports hold row 1, so this is sampling and not a dispute.
- **Row 3**, whether any row goes red. Explained by A's wider run.

## Unsure pairings

- **8 (B MINOR 4) with 16 (A MINOR 2).** Both concern an unread pair not being refused where the text says so. Kept apart: A faults tier 3 against DESIGN and accepts that the question refuses; B faults the question against the README, the module doc and the ruling, and accepts tier 3. Fixes and places differ. Pairing them would make bilateral 7, only A 17, only B 8, total 32.
- **11 (B NOTE 6) with 23 (A NOTE 9).** Both comment on the narrowing's justification. B asks for a sentence, A for sign-off. Kept apart.
- **20 (A NOTE 6) with 6 (B's half on `arm()`).** Both touch "a sign, never a size", but A's is `held_apart` read by the question and B's is an unread accessor. Kept apart.
- **3, 4, 9, 10, 18, 19.** Each report puts its unguarded checks in one MINOR 5. Split by the check left unguarded, since two are shared and four are not. Counted as one topic, "checks with no red row", they would be a single bilateral item: bilateral 5, only A 16, only B 7, total 28.
- **5.** B's wider claim about the two functions' parallel sequence is kept inside the shared `deep` item.

## Totals

- Distinct findings: **33**
- Bilateral: **6** (1 to 6): 4 MINOR, 2 style
- Only B: **9** (7 to 15): 1 MAJOR, 3 MINOR, 2 NOTE, 3 style
- Only A: **18** (16 to 33): 4 MINOR, 4 NOTE, 10 style
- Severity divergences among bilateral items: **none**

## Tally (rule 6)

**One finding qualifies: row 7 (B MAJOR 1).**

- (a) Unilateral and raised as MAJOR: yes. A never mentions the short arm or a `Narrow` on faces that part.
- (b) Class: code, in what tier 3 refuses. Yes.
- (c) Dedup: separate from row 1. Same function, another branch, another wrong answer, and a fix to row 1 leaves it. Counts once.
- (d) Demonstrated by execution: yes, **at the level of `Sector::read` only**: the reader was run and gave `Err(Narrow)` where the same form at a longer arm is kept. No whole body was built, and B's confidence is "likely". Rule 6(d) asks for a red probe or measured wrong value and does not ask for a body, so it is met as written. If the orchestrator rules that reading at the arm is the intended meaning of `Narrow`, the value is not wrong and the tally falls to zero.
- (e) Fair pair: neither report discloses an interruption, a glimpse of the other lane or a relaxed method. The briefs were not seen, so this is the orchestrator's to confirm.

Unilateral MINORs, by row: A 4 (from three of its findings: 2, 4, 5), B 3 (from two: 4, 5).
