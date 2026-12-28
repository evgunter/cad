# PR 11965: the single review, and what the orchestrator decided

Reviewed at f0c186dc9c144f9e51898088c5e7d5897618f14a. 0 MAJOR, 2 MINOR, 10 NOTE. The reviewer was asked to stop on time, so what it lists under "Not run" is owed by the lane where a line below says so.

## Decisions

| Finding | Decision |
|---|---|
| **N5** (nine boxes with their members' names and another record) | FIRST. For each: does main have it, which predicate differs, does the drive certify, part or split? One that certifies on the head and not on main, or one whose record differs by a verdict that this PR adds, is a MAJOR and comes to me at once. If main has all nine for the same predicate: a row with the seeds |
| **M1** (a sense follows the member order) | TAKEN: not this PR's fault, so a P1 row in `work/borders`, with `line 139` as its document, after a search for a row of the same cause; the body says what was seen (38 of 1,437) and drops "of 327 one does" as a statement about lumps in general. No cure here |
| **M2** (ordinary edges are renamed because an end of theirs is) | TAKEN: said in the body in a sentence of its own, with `point 213`. The lane also RUNS it: a fillet saved on that edge under the old name refuses loudly with a readable word, and one saved under the new name builds |
| N1, N2, N3, N4 | Into the body as they stand: 100 of 4,290 documents' names change, all old ones answer as vanished, none lands elsewhere; none refused in any order. N3's `line 10042`: one look, since the same document is flagged on main; a line in the row of M1 or none |
| N6 | TAKEN: ask that the edge lies on the seam's line where the reading is at hand, or else the comment says what is asked and what is not, and a curved edge tangent to the line held by a merged wall is built once |
| N7 | TAKEN as a check: a counterexample with two vertices that both pass, or one sentence why a second one cannot do harm |
| N8 | TAKEN as a run: a union whose operand A holds a divided set, joined again with a third body, head against main. A name lost there is a fault of this PR |
| N9 | Nothing to do |
| N10 | TAKEN: one sentence on the names page |
| Style, the two stale docs and their class | TAKEN, with `NamingError::SharedRim` and `rim_among` searched too |
| Style, `fused_sense`'s two kinds of `None` | TAKEN: two answers get two names. "One ends here, a point that the fusing made" refuses as before unless the documents show that the new arm is right there; the count says how many documents each choice moves |
| Style, `order.truncate`, shadowed names, `along`'s comment, the *Not yet*, the dropped corner of the other operand | TAKEN |
| Style, the corner set built twice | A line in a row, unless a shared function falls out of the fix: `Flush::member_vertices` reads other sources |
| Not run: claim 9 | The lane runs the four mutants; one that survives gets a row |
| Not run: claim 6 | One document each: a fillet on a renamed cell, and a second operation on a mirrored copy of such a lump |
| Not run: head against main in every order, round documents | One run, by the reviewer's probe |

The fix pass is read by the orchestrator. No second review, unless N5 or N8 turns up a fault of this PR.

---

The report, as delivered:

# Review of PR 11965 at `f0c186dc9c1`

**Verdict: APPROVE-WITH-FIXES.** I found no MAJOR. The fixes are two stale comments and one claim in the body. The review was stopped on time, so several checks did not run. The largest gaps are the mutants, the PR's own rows, and any real node that refers to a renamed cell (see "Not run").

"Main" below is the merge base `4a85bbddd08`: the PR's three source files put back, and the same probe built on them.

## MAJOR
None.

## MINOR

**M1. The body's "of 327 [pairs] one does" does not hold for ordinary drawn lumps.** DEMONSTRATED, sure.
- I drew 1,437 documents: two to four wedges about one line or one point, less, bus, meet, and, or listed, in every member order.
- In 38 of them the order changes names on a result whose cells stand at the same places. In 4 more the bodies themselves differ.
- 36 of the 38 differ only in a sense: `Enters` in one order and `Leaves` in the other, on an edge the lump joined from two parts. The lump's own names were the same in the one-per-document samples I read.
- Smallest case: `line 139`, two wedges, slab ∩ lump. The vertex at (2.5, 0.5, 6) reads `Crossing{.., Enters, ..}` in one order and `Leaves` in the other.
- **Main has it too**, checked on `line 13`, `139`, `267` and `point 113`. So it is not this PR's fault, but the body reads as if member order were settled, and claim 5 ("same names in every order") is false.
- N2 says "One edge is read as its body stores it". Here the stored direction follows the member order.
- I found no tracker row for it by a text search, which was not exhaustive. It wants one.

**M2. The body does not say that ordinary edges are renamed because an end of theirs is.** It says "an edge that cites one", without a consequence. DEMONSTRATED, sure.
- Example `point 213`: the slab's own vertical edge is `From(slab, edge)/Ends[.., From(lump, corner)]` on main. That name no longer resolves here.
- A fillet or chamfer saved on that slab edge should therefore break, loudly. I showed this through `resolve`, not through a fillet node.

## NOTE

**N1. Old names never land on another cell.** DEMONSTRATED for the first member order, sure within the sample.
- I took main's names of 4,290 documents (1,476 line, 1,497 point, 1,317 round) and resolved each on this head.
- 100 names changed. All 100 answer `Vanished`. None resolved to another place, and no document named on main is refused here.
- 25 documents refused on main are named here: `SharedRim` 15, `OneOperandSeam` 10.
- Offers were not read.

**N2. Every order, head against main**, on 698 further documents (319 line, 379 point): no document and no order is refused here that main names. 3 documents are gained. Documents with a same-body order difference fall from 11 to 8 (line) and 15 to 10 (point). I did not classify those by cause. DEMONSTRATED, sure.

**N3. The sets hold the right corners in what I drew (claim 4).** DEMONSTRATED, likely.
- My audit asks of each result vertex: is every corner cited at that point, does it bound a face held about the vertex, and is a corner missed where an operand's edge ends there.
- On the 698 documents, documents with a missed corner fall from 7 to 1 (line) and 4 to 0 (point).
- The one left is `line 10042`, a union. The vertex at (2, 1, 3) is named `From` one part's corner while an edge of the lump ends there at another corner. Main flags the same document. Not traced; it could be my audit. Unsure.
- `CORNER-NOT-HELD` on `point 7009` gives the same name on main.

**N4. The pinch scenes of `touch_reread_rows` are right.** DEMONSTRATED at rest, sure.
- I printed the operand faces about each result vertex. In both quad arches, the vertex named by the apex alone holds only the apex's faces, and the one named by the set holds both corners' faces.
- So the cone split's copy, whose fusion partners stay on the other copy, is not misnamed there. No code enforces that; I found no counterexample.

**N5. Over a box of ±1e-3, no box named one way with a member that names another (claim 8).** DEMONSTRATED, 53 boxes that built, likely.
- 44 had the same names and the same record. **9 had the same names and another record** at one or more members: `line` 8 and 40, `point` 39, 41, 56, 67, 79, 83 and 99 among them.
- I did not compare those 9 with main, or trace them, and did not check whether any box certifies. Unsure whether it matters. The PR's row shows equal records for its two documents only.
- No round document built over its box (5 tried).

**N6. An edge that `along` takes is never checked to lie on the seam's line (claim 3).** BY-INSPECTION, likely harmless.
- The comment says such edges "lie flush on its line". The code asks only that the edge was classified there and bounds either side.
- For straight edges I found no violation: a wall cannot have a second boundary edge pass through the inside of one of its edges. Slab edges are excluded, since both sides hold faces of one operand.
- A curved edge tangent to the line, held by a merged wall, is the open case. I built none.
- `sense_of` always has a row for these edges, because they are drawn from the same list.

**N7. `descended` asks for all of a set's corners but can take one vertex too many (claim 7).** BY-INSPECTION, unsure.
- A lump can hold `Merged{a, b}` and a bare `a` at one point (the quad arches). A finished vertex that is the first plus another member's corner says both a and b, so the bare `a` vertex passes as well.
- The name comes out the same, since the set already holds `a`. `MemberVertices::corners` gains a key and `tied` can be over-set.
- I saw no refusal that `descended` newly causes. `point 33` now gets past main's `OneOperandSeam` and stops at `PINCH_UNSAID`, a class with a row on BORDERS.

**N8. A set is recorded as `Parent::Elsewhere`.** BY-INSPECTION, unsure. By `groups.rs`, no later fold step carries such a group. A single corner of the A operand was `AOperand`. What a union then loses for a divided set was not looked at.

**N9. Curved walls are named sensibly where they build (claim 1).** DEMONSTRATED on five documents that main refuses, likely.
- A cylinder and a wedge touching on a ruling, cut from a slab (`round 208`): the crest is the seam of the two walls, and its ends are sets of two corners.
- Two discs of tangent section joined with a slab (`round 138`): the edge is the seam of one rod's wall and the other's merged wall.
- Most round documents refuse in the kernel, so this is thin.

**N10. What the naming no longer catches (claim 2)** is said in the doc of `one_operand_chord` and in the PR's third row. The names page does not say it. Whether the at-rest validation sees such a body was not checked.

## Style
Questions exercised: Q1, Q2, Q3 (by reading), Q4, Q7, Q8. **The first two matter most.**

- **Q4, stale. `rim_holding`'s doc** (`emit_topo.rs`, about 5184): "None, or more than one, and the caller refuses the pair: the chord does not pick an edge, and no other rule does." The caller now names the seam. Sure.
- **Q4, stale. The comment over `SeamSide`** in `name_boolean_edges` (about 2113): "when nothing picks one, `NamingError::SharedRim` is what the arm below says". That now holds only where one face is on both sides. Both are one class: prose that rests on "a chord between two faces of one operand lies on their edge". I would also look at the docs of `NamingError::SharedRim` and of `rim_among`. Sure.
- **Q1. A seam's end is read in two arms**: `fused_sense` with its `bounded` test, and the `along` loop under its `None`. `fused_sense` answers `None` both for "no such seam" and for "one ends here, a point that the fusing made". The second used to refuse outright and now falls into `along` too. I found no wrong name from it, but listed tools were outside my place audit. Likely.
- **Q1. The corner set is built twice**, here and in `Flush::member_vertices`, with different sources (fusion partners there, position and held faces here) and one page rule over both. Likely.
- **Q7. `order.truncate(own)` inside the loop that reads `order`** makes "keys joined by a null edge are asked only where none of its own has a name" a side effect. Two lists would say it. Likely.
- **Q7. `name` and `lineage` are shadowed** inside the `for other in order` loop by values of another corner, while the outer mutable ones are rewritten a few lines later. It reads wrongly at first sight. Likely.
- **Q2. The `along` comment states flushness that nothing checks** (N6). Likely.
- **Q8. The names page says "whatever the operation"**, and the refusal of an untold edge of a fused tool is said only in the code. A *Not yet* belongs beside the rule. Likely.
- **Q8. The dropped corner of the OTHER operand.** The page says "the set is a corner of its own, whatever else the result holds of either", which does not plainly say that the other operand's corner is left out. The code comment does ("A's where both operands fused here"). Unsure.

## Ran
- `names::emit_topo::touch_reread_rows::a_vertex_read_twice_names_its_result_in_every_op`, with a print added: passes.
- The drawn hunts above, on head and main. All runs were `f64` at the default ε, but for the boxes.
- About 70 documents with a second cut by a turned copy of the result. No panic in the names, and no set nested in a set. The panics logged there came from my harness placing a body that had refused or was empty.

## Only read
The diff, the names page (N1 to N4 in large part), `one_operand_chord`, `rim_among`, `name_boolean_vertices`, `senses_at`, `fused_sense`, `fused_partners`, `operand_vertex_keys`, `descended`, `entity_set`, the PR's test file and its tracker rows.

## Not run
- **Claim 9: none of the four mutants.**
- **The PR's own rows.** My example binary for them had not finished building when I stopped.
- Claim 6: no document with a fillet, chamfer, mate or measure on a renamed cell, no saved file, and no mirror, pattern or transform of such a lump.
- Claim 2: the at-rest validation of a faulty crest.
- Claim 3: a tangent curved edge, and the place audit on listed tools.
- Claim 1: `RimPick::Several` with two holding rims was not built on purpose.
- Claim 8: the poses named in the brief were not built on purpose; the ends were drawn at random.
- Head against main in every order for round documents had not started.
- Clippy, the gates, and any other suite.

## Probes
Two commits in `/home/user/rv-11965`, not pushed:
- `2dfb899940c`: `crates/editor-core/examples/rv11965.rs`. Use `rv11965 <line|point|round> <from> <to> <orders|show|box|dump|read>`; the document numbers above are its seeds.
- `e5e7814a849`: `rv11965_rows.rs`, the PR's rows in a small binary. It has never been seen to build.
The print added to `touch_reread_rows` is saved, uncommitted, in the reviewer's scratch directory.

