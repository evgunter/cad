(review of PR 10194) Second report, adding to the first. Head reviewed: 0f1746cb3a8. The branch has since moved to fb6e50d26ba; I built and ran nothing there. I did read that `PlacementEditor::follow` is unchanged, so findings 1 and 2 should still hold.

Result: claims 2, 3, 5 and 6 hold. Claim 7 breaks for one of the three questions. Claim 4 holds except for one spelling. No MAJOR.

Tests: `ux/review-deleted-body-tests-2`, two commits on 0f1746cb3a8 (tip 2f268b883): editor-core and viewer `tests/review_10194.rs`. They start from the first round's file, minus the pick test your new decision made obsolete. Both files clash by name with the ones you already merged, so take the new functions rather than merging.

FINDINGS

1. should-fix, confidence high. `crates/viewer/src/placement.rs` ~5732 (`follow`, the `PlaceAsk::Source` arm): the "which source" question keeps offering a source that no longer reads the body.
   - Steps: `left` and `right` read box 1; Place on box 1 asks; `left` is re-pointed onto box 2. The question still offers both. Choosing `left` lands with no refusal and places a copy of box 2 into box 1's space.
   - The arm asks only whether each source still resolves, not whether it still reads the body asked about.
   - Older than this PR (main never closed this question), but this is the arm the PR adds.
   - Red: `asked::review_a_source_re_pointed_is_not_offered`.

2. should-fix (small), confidence high. Same arm: with three sources, deleting one closes the question though two are left to choose from. The comment there says "With one left there is nothing to ask". New with this PR.
   - Red: `asked::review_one_source_of_three_deleted_keeps_the_question`.
   - One fix for both: hold the body in `PlaceAsk::Source` and ask `place_asks` again, as the `Name` arm does, taking its new list.

3. nit, confidence high. `crates/editor-core/src/eval/mod.rs` ~7363: an UNNAMED source that reads the named `bracket` still says the gone body by id ("its source reads #43:…"), though `bracket` is there to say. The named read is looked for only at the seat, not down the sources.
   - Red: `review_evaluation_says_what_the_seat_reads`. fb6e50d26 rewords the nameless case ("a body that was deleted"), so this may be moot; the test wants `bracket` and would stay red.

4. nit, older than this PR, confidence high. `crates/viewer/src/session/refuse.rs:1645`: over a stranded source, `TakeFromProduct`, `AddPattern` and `AddFusedPattern` refuse with "a selection names cells of a body, not the body", which is false of what was asked. From reading, the panel shows no "take out" for such a copy, so a person can only delete it (which works).

CLAIMS

2. Holds. By diff, `SourceBodyGone` is built in one place, `insert_into`, only where the node has no signature, which used to be the `unreachable!`. So nothing main accepted is newly refused.
   - Viewer doors: 25 presses, each over a live and a stranded document (group list add/take/whole/into the world, take-overs by union and pattern, bundle writes, own space, place, re-point, deletes). 0 panics, 0 `SourceBodyGone`.
   - The viewer refuses or accepts first: placing `bracket` says "an unnamed variable is not in this document". So none of these presses shows the new sentence.

3. Holds. Same three seeds, 70 walks x 28 steps each: 5628 presses, 1946 met a dead read, 193 refused as gone, 0 panics.

4. The sentence reads:
   - source: "its member 2 reads bracket, which no live operation defines: the operation it read was deleted"
   - source of a source: the same, naming `spare`, the one at the seat
   - member of a deleted pattern: names `grid` where the pattern has a named source, else an id
   - deleted source, or a node read directly: an id, as no name is left
   - Not tried: a source deleted while its body lives. From reading, "the operation it read was deleted" would then be false.

5. Holds. I evaluated the last document of all 210 walks: 624 nodes whose own words read a stranded source, and none got a value. I saw no node say it twice, but only by reading output, not by a test.

6. Holds. `cargo test -p pncad-py every_edit_arm` passes (it failed at 5afd52fc24e). No Python was run.

7. By question:
   - Name (asked by the pick): goes on deleting the body, deleting its one placement, naming the source elsewhere, and undoing the first placement (your test). Kept, text included, on an unrelated edit, its undo and redo.
   - Name (asked after choosing among sources): kept on an unrelated edit and its undo; goes when the placement is deleted. Redo not tried.
   - Source: kept on an unrelated edit and its undo; goes when the body is deleted; findings 1 and 2 otherwise.
   - Placement: only main's existing delete test, which passes; undo and redo not tried.
   - Open: I called `Tools::document_replaced` directly and the name question goes. I did not open a file through the app, or try it with the other two questions.
   - When a name question goes, the typed text goes with no notice. That seems right to me; say if you want it said.

RUNS at 0f1746cb3a8
- editor-core `review_10194 named_source every_suite`: 33 passed, 1 failed (finding 3).
- viewer `review_10194::asked place_live group_pick`: 33 passed, 2 failed (findings 1, 2), 1 ignored.
- viewer `review_each_door`: passed.
- CI on this head: "gate ok", app, lint, slow set and Python were cancelled when the branch moved, so this head never had a full CI result.
- Not run: clippy on my tests, and any pictures.

I am stopping here and stay available for a question.
