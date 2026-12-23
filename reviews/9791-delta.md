(9791 reviewer) delta: 71d2ba071 → 56caf94e7

**Verdict: merge.** Both earlier findings are fixed at the cause. I have one new should-fix, which does not need to block: main has the same behaviour on the row that closes a loop. The branch has since moved to 56699c961, which I read: it only re-wraps two doc lines in `sketch.rs`.

## Findings

**should-fix 1 (sure). A dead end's step moves to the close when the close is written.** This breaks claim 6 of the PR body, and your claim 2, on that one row.
- Where: `crates/viewer/src/sketch.rs`, `preview_replayed`: `drawable.stopped.filter(|_| unfinished)`. The kernel files `CuspDoublesBackOverLeg` against the step that finishes the loop (`cusps_leave_on_arcs`, `crates/profile/src/path.rs:4040`).
- In the app: `at, line to, line to, cusp, line of length, head, fillet, at`. After rows 5 to 8 the pane says quietly "loop 0 step 4: the cusp at (0.04, 0.03)…". Write `line to Start (close)`, and the same sentence turns red and says "step 8", the close. Row 4 is still the culprit. With 5 rows before the close it says "step 5".
- Closing can also replace the true reason with another one. On `at, line to, cusp, line` a close says "step 4: this junction's turn … is zero". With a filleted side pending it says "step 5's fillet, not resolved at the close". Fixing either still leaves the cusp.
- My new row `review_a_dead_end_keeps_its_step_when_the_close_is_written` is red at head for this.

**nit 2 (sure on the fact, unsure it matters). "its last row has to end at "Start (close)"" is not how a rounded outline ends.** Its last row is the verb "close with the fillet" (`sketch.rs:3007`). "Start (close)" is a target of `line to`, and `line to` is not allowed at the tip after a fillet. A person rounding every corner reads this sentence for 12 rows, and it names something that row's menu does not lead to. The wording is not from this delta. The PR body's table does make it the main sentence of the rounded first minute.

**style 3 (sure).** Two rows in the merged reviewer files are `#[ignore]`d and only print: `review_print_dead_ends_and_stand_ins` and `review_dump_dead_ends`. They were my exploration and hold nothing.

**style 4 (likely).** `prefix.rs`, `drawable_prefix`: where two different geometric refusals exist, the longest prefix's kind wins. The step stays put within one kind only, which the doc does say. A chain stopped by a flat fillet and then by a straight cusp would change sentence and step, both true. I read this and never reached it: every stop in 22,000 random walks was a straight cusp.

## Your claims

1. **Nothing read the removed close: held**, by reading every reader of `hold`, `unfinished_refusal`, `LoopEnd::Unfinished`, `has_unfinished_chain` and `refusal` in `crates/viewer/src`.
   - The sentence is read in two places: the pane, and the reason on greyed Extrude and Revolve (`pane/create.rs:2411`). Both take the new value from the same `hold`.
   - A placed or dragged point (`Standing`), the tip marks (`viewport.rs:302`), the wait on commit and `says_unfinished` treat an unfinished loop the same with or without a reason.
   - I found no separate reader in the on-face form or in a step's handles. I did not drive the on-face form.

2. **The reason is true, at the step that first raised it: held for every unfinished chain, broken on the closing row (finding 1).**
   - 22,000 random walks. After each stop I looked for a continuation that replays whole, 40 tries per stop, besides the walk's own later steps. None was found, and no reason or step changed as steps were added.
   - That includes stops first raised through `ended_at_its_anchor`.
   - Anchors placed from 6 m before to 2 m past a fillet's end, including exactly on it and 1e-13 to 1e-4 past: where the kernel takes the steps, nothing is said to stop them. Where it refuses, the refusal is of written steps.
   - With the `before.is_empty()` guard removed, my new row and the lane's assertion in the outline row both go red, on the made-up refusal of the entry.

3. **Quiet where drawn, loud where nothing is: held.** I dragged three numbers in the app, 120 moves each: a first leg's x, a filleted side's anchor, and the leg after a cusp.
   - The verdict changed only when the number crossed a real limit. A first leg dragged through 0 is loud at exactly 0 m, where the kernel refuses it.
   - With the button held and the pointer still, nothing changed over 10 frames.
   - The dragged field never moved. What sits below the sentence does: "Discard pending changes" shifts by up to 60 points as the sentence wraps.
   - "Loud where nothing is drawn" comes from refused written steps. I found no unfinished chain that is stopped with nothing drawn.

4. **The first minute: held, with nit 2.** I looked at pictures of the rounded start at 1 and 5 rows and of the closed dead end, and read the straight and arc starts through the lane's row.
   - At one row the viewport is empty and the pane says why, which helps.
   - At 5 rows two sides and their fillet are drawn and numbered.
   - "Loop 0" and "step 4" match the row numbers beside them.
   - I started from an empty document with a profile added by the session. I did not click through Add.

5. **My rows still check what I wrote them for: held.** I diffed them against f86f7ff9b.
   - `review_a_first_leg_is_only_not_closed` has the same assertions.
   - The dead-end row is stricter: the whole sentence, its step and the drawing.
   - The outline row keeps the 400 seeds and both floors, and adds a check.
   - The app click row lost only its pictures.
   - `review_what_a_live_chain_does_not_draw` used to print only, and now asserts.
   - All pass here.

**Undo and redo:** on a closed dead end, the first undo discards the pending edit and says so. Redo brings the committed profile back.

## Not run
The full viewer suite, the GPU rows, the editor-core suite, and clippy on my two new test edits (rustfmt is clean). I did not repeat the lane's gate.

## Style questions exercised
Q1 (parallel roles: `leaving_arcs` is now one home, and no second ladder or second close is left) and Q2 (comments: no stale mention of the removed names in the touched source or README).

## Tests
`ux/unclosed-chain-reviewer-tests` at `3b379ccab6724a56ed04b6a63c4cb80ec31b788e`, one commit on 56caf94e7, fast-forwarded:
- `review_a_dead_end_keeps_its_step_when_the_close_is_written` (viewer): **red at head**, finding 1. Do not merge it without a fix.
- `review_a_reason_to_stop_is_true_and_stays` (profile): green. 800 seeds, probably slow in an unoptimised build, so it may need the slow set.
- `review_an_anchor_at_its_fillets_end_stops_nothing` (profile): green.
