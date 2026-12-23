(9153 reviewer) Delta at head 0f9f0e4304.

**Don't merge yet: two things must change, both small.** Everything else you asked me to try to break held.

Tests: `ux/ev-holes-checks-reviewer-tests` at 15ef4c545727f6ed6388822349915857112ddca1, one commit on this head, fast-forward from ec4ae4751.
- FAIL at head: `a_boolean_tool_waiting_is_not_lost_without_a_word` (1), `what_is_said_to_be_in_the_product_is_in_it` (2).
- New and passing: `each_member_moves_the_family_to_a_held_tool` (3), `of_several_moves_the_one_read_through_a_shell_is_named`.
- The generated presses now also put bodies in the product, draw some elsewhere, and check the space chosen and its name.

## Must change

**1. should-fix, sure. The Boolean tool waiting behind the placement editor is still lost without a word.** `tools.rs:783` (`put` clears `aside`), reached from `open_placement` (917) and `open` (764).
- Driven: Boolean, subtract, pick two copies held both ways, "Edit the placement". Then press "edit placement" in the Properties below, on the same Place 2, and Close. The Boolean tool does not come back. The status line says only "the changes pending in the placement editor were discarded — the editor was opened again", with nothing about the picks.
- The same happens on opening another placement's editor, or another tool from the menus (shown by the test, not driven).
- It breaks the button's own hover, "the boolean tool comes back with its picks when it closes", and the README's same promise. The other-placement case is the likely one: where another node reads the copy, the panel says to "re-point what reads it", and when the reader is a mated copy that means opening that copy's editor.
- Keeping the tool waiting while one placement editor replaces another would cover the first two. For another tool, saying that the picks went is enough.

**2. should-fix, sure, uncommon. The panel says a body is in the product when it is not.** `session/refuse.rs:1648`, from `stage_creation`'s product case.
- Place 1 stands in the world, the product is a shell of it (Shell 1), and the plate is held by its own mate. Subtract Place 1 from the plate: "Place 1 is in the product, which holds only bodies in the world". The product holds Shell 1, not Place 1, so the person looks for something that isn't there. Main case (the operand itself in the product): the sentence is right.

## The claims

1. **A press writes only what it names: held.** 120 documents (seeds 0–119), half with bodies in the product: 1880 named presses and 59 of "each member". Of these 446 used the second or third operand's space. Placements written equalled those named every time, no press offered with a named placement was refused, nothing drawn shifted, and every undo was exact. 8 readers went red, each because the new boolean failed on its own geometry.
2. **Space chosen by outcome, in order, and named: held.** The label named the space used every time. For unions I also put each passed-over space first, and it was passed over again. No edit-door words are left: 203 before, 0 now. 57 picks had no button: 52 drawn elsewhere, 5 still read. Two of those five were flagged at first as withheld although they work. That was my check's error: it missed a reader that was already red. With the check corrected, seeds 0–29 pass. The words name what is in the way, except in 2.
3. **"Edit the placement" brings the tool back: broken** by 1; the direct way holds. Driven: Close with a held draft says the draft was discarded and the tool returns with its picks. "Strike the 1…" then Close returns the tool with a live commit. A first undo takes the draft and says so; a second undo, which removed a picked body, says "the body kept pick (Place) is no longer in the document; the tool dropped it".
4. **An empty result says why at once: held.** Driven at 1500x950: after the press the new node is selected and "empty: its operands share no material" stands at the top of its panel.
5. **The merges kept both rules: held.** I read the remerge diffs: each conflict keeps both sides (9815's `DropWhy` and one leaving rule, 9789's profile tool, this PR's `aside`). Driven: the press selects what it made, and one undo restores the document and the earlier selection, Pattern 1.

## Your two rows for my MAJOR

Both are right. `a_row_in_the_product_is_cut_from_a_plate_brought_to_it` is what a person would want, and better than the sentence I asked for. `a_row_in_the_product_and_a_held_copy_say_what_is_in_the_way` pins the remaining no-button case in plain words. In the app the offer reads "Place Extrude 1 into the world and …", with "Extrude 1 and Pattern 1 are in two spaces; this relates them as they are drawn now" under it.

## Earlier findings

1–7 and 9 are answered, apart from the two items above. 8 stays, as ruled. 10 is still open: `work/ux/a-combine-drops-a-free-moved-operand-back-where-the-model-has-it.md` is unchanged and cites functions this PR deletes.

## Small, not blocking

**3. nit, sure. "Each member" that moves the family had no test.** `session.rs:4896`: relating the one member instead of the family leaves the PR's rows and 20 generated documents green, and the offer disappears. My passing row goes red on it.
**4. nit, likely.** Where nothing lands, `relating` (`session.rs:5565`) stages the whole run once per operand space. Read from the code, not timed. It matters only for many operands in many spaces.

## Checks

`named_press`, `pattern_member_pick`, `each_member` and `placement_target` pass at head. I broke the code five more ways: other spaces tried, which move is blamed, display key, each member's reason, each member's family. The first four turned a test red; the fifth is 3. `viewer-rosters.sh` and `work.py lint` are clean. I did not run the whole suite, clippy or the other gates.
