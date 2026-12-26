**Correspondence coding, reviews A and B at 30df0696.** I read both reports, rules 5–7, and the code at that commit in `topo/src/loop_joints.rs`, `editor-core/src/eval/wire/face_loop.rs` and `sweep/src/blend/surgery.rs`. I ran nothing, so "demonstrated" means as the report states it.

Both verdicts are APPROVE-WITH-FIXES.

| A | B | Defect | Sev A / B | Coding | Evidence | Class |
|---|---|---|---|---|---|---|
| 1 | 1 | Sweeping a face loop that is one closed circle refuses as a "kernel bug … minted twice"; PR body and README N1 claim a tie | MAJOR / MAJOR | BILATERAL, no divergence | demonstrated, both | code (plus false doc claim) |
| 2 | – | Smooth joint whose third edge is stored `Intersection` is read as a corner, so the profile refuses with a recourse the user cannot follow | MAJOR / – | **UNILATERAL A** | demonstrated (p01, p11); cause by inspection | code |
| 3 | 4, 9, claim 10 | Refusals and guards (`Unfollowed`, `OtherBody`, `SeveralLoops`, `AnotherWalk`, cusp as seam) can be disabled with tests green; PR body overstates what holds them | MINOR / MINOR (4), NOTE (9) | BILATERAL; diverges on `SeveralLoops` | demonstrated, both (planted faults) | test-gap |
| 4 | 8 | Four-edge vertex refusal prints arena keys, and its recourse does not help | MINOR / NOTE | BILATERAL, severity diverges | demonstrated, both | contract-API (message) |
| 5 | – | PR body misstates how the memo key holds edge names | NOTE / – | UNILATERAL A; B claim 7 touches (describes the key, does not fault the body) | inspection | claim-only |
| 6, style 4 | 10, fault 13 | Stretches on another body index are filtered out before `PartlyOff` is judged | NOTE / NOTE | BILATERAL | reach by inspection, both; B also has a surviving fault | code |
| 7 | – | No CI evidence at this head (draft, jobs skipped) | NOTE / – | UNILATERAL A | inspection | process |
| "did not get to" | 2 | An untouched corner is renamed when an edge beside it is joined, with 0 offers | unrated / MINOR | BILATERAL by mention only (close, below) | demonstrated by B; A by inspection, open | code / contract-API |
| – | 3 | No test draws on a face whose chart differs from the body's x, y; dropping the chart map stays green | – / MINOR | UNILATERAL B | demonstrated (planted fault 20) | test-gap |
| – | 5 | Viewer shows no preview for a draft holding a face loop, and does not say so | – / MINOR | UNILATERAL B | inspection | code |
| – | 6 | A union after a cut makes the hole's old edge refuse; PR body does not say how ordinary that is | – / NOTE | UNILATERAL B; A3 (p12) touches a union that no longer resolves | demonstrated | contract-API / disclosure |
| – | 7 | "One closed ellipse builds" holds for the profile only; extrude refuses | – / NOTE | UNILATERAL B; A "did not get to" touches (close, below) | demonstrated | claim-only |
| – | 11 | `keep_grid` cannot keep a face loop's step id; disclosed only in a code comment | – / NOTE | UNILATERAL B; A "did not get to" names only "the viewer keeping a step's id on edit" | inspection | contract-API / disclosure |
| – | 12 | README N1 and N5 gained normative sentences; check the approval | – / NOTE | UNILATERAL B (its tie sentence is finding 1) | inspection | doc / process |

**Style, one group per side**
- **Shared:**
  - The false README tie sentence (A style 1, B ★Q5).
  - `doc_face` matching the chart again with its own `unreachable!` (A style 2, B Q2).
  - Comments not re-wrapped (A style 3, B Q7), with three of the same sites.
- **A only:**
  - The `loop_joints.rs` module doc saying `Intersection` is a crease. This is the doc face of A2 and dedupes into it.
  - The filter in A style 4 has no comment explaining it; B raises the filter itself as finding 10.
- **B only:**
  - Doc comments naming `edge_line` where the code uses `side_line`; the `face_loop()` test doc; five near-synonym predicates; the one-body question asked in two places; three walks over `RoleSeg`.
  - "Joined lines" written out twice; `PieceRun::pieces` "authored order"; `PieceRun::ordered` judging by its first element, unsorted run green (fault 19); the `chart = select` rename; `face_loops` doing too much.
  - Module doc omitting the cusp; ties in walk order; `AnotherWalk` a guard with no known case; `NotOnTheFace` wording; the `offers` doc sentence.
  - `AnotherWalk` and the `face_loop()` doc overlap A3 in substance.

**Unilateral numbered findings, by severity**
- A not B: **1 MAJOR** (A2), 0 MINOR, 2 NOTE (A5, A7).
- B not A: **0 MAJOR**, 2 MINOR (B3, B5), 4 NOTE (B6, B7, B11, B12). If B2 is recoded unilateral, this becomes 3 MINOR.

**Tally candidates: one, A2**
- **(a) met.** A raised it as MAJOR. B never mentions it. B's bodies include uprights filleted or chamfered and, separately, a filleted hole rim, but no top rim blended over filleted uprights. B's claim 1 says the loop-is-the-body's claim "stood, except finding 1". B's only `Joint` finding (B8) is the four-edge refusal, a different arm.
- **(b) met.** Class is code: a wrong joint classification makes an ordinary profile refuse. The false module doc is a by-product.
- **(c) met, counts once.** It absorbs A style 1's `loop_joints.rs` half, and the parts of A's claims 1 and 6 that cite it. It is separate from A1, which is duplicate name minting in the sweep emitters for a loop with no joint. It is separate from A4, which is the `Valence` refusal raised before any wedge is read, though A met both on the same body.
- **(d) met on the report's word.** Probes p01 and p11 gave the refusal ("sin φ = -1.11e-16 … zero at tolerance") and eight joints reading `(Corner, Stored)` with at least one smooth. The cause in `attach_contact` is by inspection only. The module doc at this commit does state that a stored `Intersection` is a crease with no margin read.
- **(e)** left to you.

There are no candidates from B: its only MAJOR is bilateral.

**Close cases**
1. **B2 (corner renamed after a join).** A never states it as a defect. A's "did not get to" asks exactly this question, gives the mechanism by inspection (corners cite the merged line, walls its constituents), and says its probe p03 failed to reach it. Your rule counts that section as a mention, so it is not unilateral. On a stricter reading of "raised" it is a unilateral B MINOR. The tally is unaffected either way.
2. **B7 (closed ellipse).** A names the same untested scenario but predicts finding 1's failure. B found a different refusal (ellipse-arc walls not built) and faults the PR body's sentence. I coded it unilateral because the defect differs.
3. **A2 and rule 6.** By A's own account `wedge_of` was already on main, and this PR is what first makes a user depend on it. Rule 6 has no exclusion for that, so I did not apply one.
4. **A3 against B4 and B9.** The survivor lists overlap on five guards but are not identical. Only A has the partition's `denotes` for a face loop; only B has the chart map (kept apart as B3) and the unsorted run. I coded the shared defect once and left A's `denotes` item inside it, as an unmatched part.
