(9815 reviewer) delta: 45e3065d72, read from 05abde77f8

**Verdict: not yet. Change findings 1 and 2 first; both are small.** Finding 3 breaks your rule 2, but the behaviour is older than this PR, so whether it is fixed here or filed is yours to rule. Findings 4 to 7 need not hold the merge. All my first-round findings are fixed for the scenarios I gave.

Tests: `ux/one-reader-reviewer-tests` at 9c142ece77, one commit on the head, five new rows in `one_reader_review.rs`. **All five fail at the head**, one each for findings 1 to 5. The nine older rows pass.

## Findings

**1. should-fix, sure. Redo loses the selection from the second press on, when that press read a pick.** `session.rs:3900`, `selection_stepped`, the Redo arm.
- Scenario: two blocks. Commit a Boolean, pick a face of the union, Commit pattern. Undo, Undo, Redo, Redo.
- Driven result: the first Redo selects the Union. The second leaves the Union selected instead of the pattern's node.
- Cause: the redo asks whether the selection equals what that press *replaced* (a face of the union). The first redo has just selected the Union node, so the answer is no. The person selected nothing in between, so this breaks the README ("unless something else was selected in between") and the PR table.
- Creation tools take picks, so this is the usual order. The lane's row passes because its second press replaced exactly the node its first press made.
- Likely fix: remember what the last undo or redo left selected, and let a redo select if that still stands.
- Row: `each_redo_selects_what_its_press_made_over_a_pick_between`.

**2. should-fix, sure. With a new space's own box selected, New plane goes into the world.** `world.rs:1616`, `datum_space`.
- Scenario: click a `Space` box in the graph, then Add. The hover on New plane reads "a datum in the world". At 05abde77f8 the same case answered a fault, which greyed the button.
- `Doc::node_space` answers None for `Node::Space` (`editor-core/src/doc.rs:1396`) because it builds no body, though it *defines* a space. So a selection that names a space is read as no selection.
- Fix: answer that space, or at least keep the button grey for `graph::is_new_space`. The row asserts only that the hover does not say the world.
- Row: `a_datum_with_a_space_selected_does_not_go_in_the_world`.

**3. should-fix, sure of the behaviour; your call on scope. New plane on a selected face takes two undos.** `tools.rs:1210`, `datum_made`.
- Scenario: pick the plate's face, Add > New plane, Undo. The plane is still there; only its seat on the face went.
- The press lands an `AddDatum`, then the editor's own `SetBundle`, as two history steps. Main has the same code, so the PR did not cause it, but it breaks "one press is one undo".
- Row: `a_plane_made_on_a_face_is_one_undo`.

**4. should-fix, sure. The line saying a half-made mate was discarded disappears after two frames under New plane.** `tools.rs:1210` to 1215.
- Scenario: Place tool, one side of a mate picked and still selected, Add > New plane. Stepped frame by frame, "Place: the changes pending in the placement editor were discarded" shows on frames 1 and 2 and is gone from frame 3. Nobody will read it.
- The seat's `SetBundle` runs as the next batch and appears to take the line down (I inferred that cause from the code). New frame seats nothing, and its line stays.
- One fix may cover 3 and 4: seat the plane in the same step that makes it.
- Row: `a_mate_let_go_of_by_a_new_plane_stays_said`.

**5. nit, sure. Redoing a Place selects the placement, which Place never does.** `session.rs:2652` records `made` for every operation, not only those where `selects_what_it_makes` holds.
- Scenario: Place a body, Close, click a face of the copy, Undo, Redo. The placement node ends up selected. By reading, `AssertQuieting` has the same path.
- Fix: record `made` only when `selects` is true.
- Row: `a_redone_place_does_not_select_the_placement`.

**6. should-fix, likely; no row. A creation that keeps the selection says nothing.** `app.rs`, `perform_batch`, the `leaving_loses` filter.
- Scenario: with an outline unfinished, press Add > New profile three times. The document goes from 4 to 7 nodes, counting from before the first press after the outline began; the pane does not change and the status line stays empty. All I saw move was the graph and "checks: 2 notes", then 3, then 4.
- A person may well think the button is dead and press again. The next undos then go to the outline first: four were spent on it before one removed a profile.
- Keeping the selection is right. A line such as "Profile 3 made; the outline you are drawing stays open" would do.

**7. nit, sure by reading. Two kinds of new mate row now go without a word.** `placement.rs:1370`, `untouched`.
- A new row struck out after a side was picked counts as holding nothing, so its pick goes unsaid. Striking it is itself a discard, so I would accept that.
- A new row whose kind or sense was changed but has no pick also counts as empty. Only a choice of button is lost.

## Claims

1. **Held for selections.** Driven with an unfinished outline: New profile, plane, axis and frame, and Add part all keep the outline and the selection. Half-made mate: New profile keeps it. New plane and New frame drop it, because each opens its own placement editor, not because of a selection. That is said, except as in finding 4.
2. **Broken by findings 1 and 5.** These held when driven: a new press after an undo, then its undo and redo; an undo and a redo with the Boolean tool open (it stays open and takes no member from either). Deleting a node I checked by reading only: the undo of a delete leaves the selection alone.
   - **Reopened file:** I drove it, and after the undo the selected face's body is gone, so the pane is left on something deleted. The README, the field's comment and the PR body all say steps are kept in memory only. That is enough; no fix needed for this merge. If you want one, selecting nothing when no press is remembered would be cheap.
3. **Held.** `select_all` is the one writer of the text selection, called by `type_over` and by the field's first draw. Typing 1, 2 or 3 frames after the click lands 7 mm. In the same frame as the click it is lost, as you ruled.
4. **First half held, second half broken by finding 2.** Otherwise a node with a space cannot be read as the world: `showings` always answers that space when nothing shows it. I read that and did not drive a hidden body.
5. **Held but for the nits in finding 7.** With an empty row present, Undo no longer spends itself on the row. The document had no earlier step in my run, so I did not see it step the history past one.
6. **Held.** I made `perform_batch` ignore `leaving_loses`, and the row goes red on its own assertion ("the outline is discarded"). `a_redo_keeps_an_unfinished_outline` goes red too. The new premise is sound.

## Style

- One reader and one writer each for selection, loss and text selection: good, and simpler than before.
- `Pressed` would read more plainly without `taken_back`, if finding 1 is fixed as suggested.

## What I ran

At the head: `drive::one_reader` 17 of 17, `place_live` 11 of 11, `one_reader_review` 9 of 9 before my new rows. I did not run the whole suite or clippy, and I left out `every_creation_labelled…`. I read the PR body; the PR has no comments or review threads.

