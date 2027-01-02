# Re-check of PR 11560 at b32eab015b

**Verdict.** I found no name that lands on an entity other than its own, and the merge lost nothing of main's. Four things are worth acting on before the merge:
- **F1:** names past a feature written once per member are not returned.
- **F2:** each lost selection is now reported two to four times. The merge made this.
- **F3:** the random test's oracle hides more than the PR body says.
- **F4:** one new test no longer tests what it says.

Two limits on "no wrong landing". A name can come back on a disjoint area of its own face (F3). A selection of two faces can become one (F6).

**Method.**
- I wrote a stricter harness. It holds every named face and edge of every body, deletes a node, and compares names, places, edits and report rows. It is `review-11560-recheck.rs`, beside this report (its logs are not kept).
- I ran it on the head, and the parts named below on main (`e9f3184a04^2`, its own target).
- "Ran" and "read" are marked. About 70 minutes of wall time.

## Findings

**F1. MAJOR against the PR's own rule, and no regression. A feature written once per member of a pattern does not give its names back.** Ran; main fails too.
- **Input:** a row of two blocks `xs`; `F = {k in xs: fillet(xs[k])}`, yielded; then a chamfer, a copy, a union with a boss, or a cut of `F[1]`; then a chamfer at another upright edge of the block. Delete `F`.
- **What happens:** the last chamfer refuses, `NodeGone` past the chamfer, copy and cut, and `Vanished` past the union. Without `F` the same recipe builds. It is the same over a plain block and over a part's copy, so 8 of 8. Read directly, with nothing between, it holds.
- **On main:** the copy, union and cut cases refuse as well. I did not run the chamfer case there.
- **Cause (read):** the lost name is `F:[Member{at, of: edge}]`. `Returning::carried_by` (`crates/editor-core/src/continuation.rs:506-518`) returns only names that start with `From`. A `Member` headed at a dead family node sets `strands`.
- `continues` (same file, :98-110) says that this fillet continues the family whole, so DM6 asks for `xs:[Member{at, of: edge}]`. The index variable is the same one.
- It is reported, never silent. The body's "What the rule is" and "Left" do not mention it, and I found no row for it (a quick search of `work/doctail`, `refs`, `doors` and `repeat`).

**F2. MINOR, a regression that a person sees. One lost selection is reported two to four times in one delete.** Ran on both sides.
- **Input:** block, boss, a third box, `U = block ∪ boss ∪ box`, a chamfer of U, and two chamfers past it that select an edge of the boss and its foot seam. Two names are lost.

| Deleted | Main: rows | Head: rows |
|---|---|---|
| the boss's placement | 2 | 5 |
| its extrude, or its profile | 2 | 7 |
| the same with a union of two, placement | 4 | 6 |
| the same with a union of two, extrude or profile | 4 | 8 |

- **Cause:** #11250 taught the re-point door to look at nested names (`taken_out_of_reach`, `edit.rs`, `Took::Reach`). `Took::Within` (`names_node`, `edit.rs:7290`) then reports the same names again, once for each deleted node that the name spells.
- **Effect (read):** `MaintenanceNet::finish` does not merge them. `maintenance_notices` (`crates/viewer/src/frame.rs:1721`) makes one notice per row, so the person reads the same sentence several times. The button's count is right, since `stranded_names` removes duplicates.
- In my sweeps nearly every lost name was said more than once. No test counts rows for a selection. `a_paint_that_spells_a_deleted_node_is_reported` counts one, for a paint.
- `Within` is still needed: on main, 3,121 names in one grid run went unsaid.

**F3. MINOR. The random row's oracle accepts any face on any area of the same plane, and the body says that it accepts only whole seams.** Ran.
- `same_carrier` (`tests/delete_hands_over.rs`) asks an edge to overlap its old stretch, unless it is a whole seam. It asks a face only to be coplanar. I called it on two disjoint rectangles in one plane, and it answers `true`.
- So the body's "the random row accepts exactly that: an edge that is named as the whole seam of two faces" is false. Real cases:
  - **Changed by this PR:** the earlier review's probe, seed 810010 (placed part, `IntBar CopyGather CopyGather CopyGather`, delete #0). The top cap of the part's copy stood at x 2.905 to 3.655 and is now at x 2.125 to 2.875, both at z 2.13. The name was rebound by the delete.
  - **Also on main:** my grid, `CAD_FUZZ_SEED=7100002`, effort 4, case 149. A merged face lands on a disjoint area, its name unchanged.
- In both, the name is of the same face and what is left of it is elsewhere, so I do not call it a wrong landing. It is the seam's surprise, for faces. The body tells the reader only of seams.

**F4. MINOR. `a_delete_leaves_a_name_that_it_did_not_strand` no longer tests what it says.** Ran.
- Its doc says that the selection "never resolved, by the name that a part's copy has only past an operation". Since #11250 the copy has the same name with and without an operation. I ran the recipe: the two names are equal, and the chamfer that holds the name builds before the delete.
- What is left is "a delete of an unrelated body changes nothing". The merge should have changed or dropped it.

**F5. NOTE. A pick's refusal is unchanged.**
- A cut whose `from` is a picked piece of a copy: deleting the block that it stands beside, its placement, or the cut's tool is refused ("leaves … with no name and more than one reader"). That was 6 of 19 deletes in my recipe.
- It is the filed row `work/refs/a-delete-does-not-follow-a-pick-of-a-piece-it-hands-over.md`. Everything else past that pick came back whole.

**F6. NOTE. A selection of two faces can become one, unsaid.** Ran.
- `D` drafts one wall of block `A` about its middle, and `A ∪ D` (or a cut with tools `[A, D]`) holds both walls. A shell opens both. Delete `D`.
- Both names return to A's wall, so the shell then opens one face, and no row says so. The names are right by DM6. Main keeps both names, and one of them denotes nothing.

## Claims

1. **Every held name comes back whole: held, except F1**, where the name stays whole but does not come back.
   - None was half rewritten in any run on the head.
   - Covered: a part within a part, a row of copies of each (`Member` over `OfPart`), a picked piece of a copy, a plain block. In most, every node was deleted in turn.
   - On main the same grid run gave 64 half-rewritten names.
2. **No returned name on another entity: held**, with F3 and F6 as the edges of it.
   - Grid of half-unit coordinates, so that walls, edges and lines are shared: seeds 7100001, 7100002 and 7200003, 520 chains, 1,040 deletes, 77,359 names held, none on another entity.
   - Seven hand recipes on shared walls and lines, 103 deletes, each node in turn: nothing wrong except that a drafted wall returns as the plain one, as it must.
   - The earlier review's `random` probe, seeds 810001 to 810151, 543 deletes. It flagged three names. Two are its class `WRONG`: I opened the one that it prints, and it is a fillet's curved face grown to full height, as the body says. The third is F3's.
   - A sharing that stops or starts makes old names refuse in silence, never move. The body says so.
3. **The oracle cannot hide a wrong landing: false as the body states it** (F3). For seams I found no counterexample:
   - None of the 1,040 grid deletes put a seam on a disjoint stretch, and I did not rebuild the probe's seed 2.
   - By reading N2, two stretches of one seam in one body both state their ends, so the bare name cannot pick between them.
4. **Every name that spells a deleted node is reported, and nothing reported still resolves: both halves held**, by runs.
   - I built the second half: every reported name is looked up in the body after the delete. None resolved, in any run.
   - A part whose ids equal the host's deleted node is not reported wrongly.
   - The report repeats itself (F2).
5. **Handed over exactly once: held.** I looked for two edits of one seat, list, source or (body, name) in every plan, and found none. Members handed to body seats, lists, sources, copies, splits and mirrors are in it.
6. **Shared callers behave as on main: held for the suites I ran, and by reading.**
   - Ran: 273 tests passed, 1 ignored. They are the copies, names-past-a-cut, takeover, DM7, cascade, split, inline and source suites of `editor-core`, with this PR's rows except the two heavy ones. I did not run `every_name_past_a_delete…` itself: I ran its recipes through my harness, every node deleted.
   - Read: `refactor.rs` and `doc.rs` are identical to main. `recarried`, `chains`, `unmarked` and `PassOn` are equal in effect. The one change is that a plain `DeleteNode` now reports `Took::Within`.
   - The viewer's re-pick rows I did not run.
7. **The merge lost nothing of main's: held, by reading.** I read the combined diff and the diff from main to the head. What differs from main is the PR's own, file by file. The head adds only the two gate paths.
8. **The PR body says what the code does: mostly.** To change:
   - "accepts exactly that" (F3);
   - "What the rule is" and "Left" say nothing of F1;
   - point 4 reads as if main looked at the top node only. Since #11250 main's re-point door reports nested names too, and the overlap (F2) is not mentioned.
   - The test counts given there I did not repeat.

The author's random row also passed on my seeds 9100001 and 9100002 at effort 5: 400 deletes, 25,528 names held.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

1. **Q1/Q4, sure.** Two doors now answer "which names does this edit strand", by different rules: `taken_out_of_reach` (by reach) and `names_node` (by spelling), both in `edit.rs`. Neither's doc names the other, and F2 is the result. `Maintenance::stranded_name`'s doc says that two rows can answer one name for "a re-point … and a delete of that node", which was the exception and is now the usual case. The class: a report made at each edit of an action, with no one place that settles it.
2. **Q3, sure.** The random row draws little of what the PR is about. It never draws an intersect, a family, a pick, a nested part or a list of two tools, and for a cut, or a union with a new body, it deletes only the tool or that body, never the node itself. F1 sits in that gap. `a_feature_deleted_from_one_member_gives_its_names_back` covers a feature on one member, and no row covers one written for each.
3. **Q3, likely.** In `every_name`, "spells a deleted node" is a substring search in `Debug` text, which also reads what stands under a part's mark. In `Chain::placed` the part's ids are the host's, so deleting the host's own block would raise a false alarm. No row does that today, so the reader is not warned.
4. **Q7, likely.** `canonical` (`continuation.rs:666`) works out the selection's kind from the first name and falls back to `Faces` for an empty list. The caller is handing over a selection whose kind is known.
5. **Q7, unsure.** `strands` is still a side flag beside a name that looks finished, and `returned` has to remember to read it. The walk now has one exit, so it is safe. It was the shape behind the earlier review's M2.
6. **Q5, sure.** The doc of `Names.wrong` in the test ("were changed and resolve to nothing by a node that is gone, or that went and nobody said") cannot be read without the code.
7. **Q2, unsure.** "A selection upstream of the delete spells nothing of it, so its names return as they are" (module doc) is an invariant that nothing checks. My runs that held every selection of the document bear it out.

## Not reached

Clippy, the text gates, the viewer's tests and its session (F2's notices are read, not seen), the Python suite, the wasm build, any other ε, mates, paint beyond the PR's own row, and minimised recipes for F3.

## GitHub

The PR is open and has no comments, reviews or threads. Nothing foreign was seen. I pushed and posted nothing.

## State left

- The author's clone is clean at b32eab015b.
- `/home/user/delete-hands-over-target` was last built at the same settings with my test modules in, so the next build recompiles `editor-core`'s test binary.
- I removed the main worktree and its target. My worktree `~/.local/share/cad-work/recheck-11560/cad` is still there and can go.
- None of my processes is running.
