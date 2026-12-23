(9887 reviewer) the change 7c6e84e862..f7c304411e

**Verdict: don't merge yet, for finding 1 alone.** My earlier findings are fixed, except where 5 says. On the real binary, a minimised window and a covered one now come up and ask, and "Close the window" then closes them.

## Must change

**1. MAJOR (sure, ran). Do what the question says over the document's own file, and yes opens the file as it was before the Save.** `app/leave.rs:132` reads the file at the press; `:163` opens that copy.
- Steps: plate.pncad open, with an edit past a fork. Open… and choose plate.pncad. The question says "Save keeps them." Press Save: it lands. Press "Open it".
- Result: the older version is on screen, and the saved work isn't. Undo and Redo reach nothing.
- The file still holds the work. But edit and Save, and it is refused as "saved since", with "Overwrite" offered. That would replace the saved work.
- It needs Open… on the file already open, so it is rare, but the person has only done what they were told.
- "What opens after yes is what was read" is right for another file. When a save lands at that path under the question, the copy has to be read again.
- Row: `saved_under_the_question_the_own_file_opens_as_saved`.

## Not blocking

**2. should-fix (sure, ran). Yes can lose a change the question never named.** `leave.rs:163`. A saved plate has an edit its folder keeps, and "wall_gap" is typed in a form. Closing asks about "wall_gap" only. Another writer saves; press "Close the window": it closes, and no reopen reaches the edit.
- README says a write between the question and its answer isn't looked for, so this is a stated choice. It is still a silent loss. Looking again at `Agreed`, and asking again only if a loss has appeared, would close it.
- Row: `yes_does_not_lose_what_came_to_be_lost_since`. If you rule the README's sentence stands, drop the row.

**3. should-fix (sure, ran; rare). A change whose state file is gone from the folder counts as kept.** `history.rs:630` reads the nodes and not the states they name. With the edit's state deleted and its node still there, `kept` says `Folder`, and reopening can't reach the edit. README says "asked of the disk". Row: `a_change_whose_state_the_folder_lost_is_not_kept`.

**4. likely, NOT run: Cmd+Q on macOS closes without asking.** winit 0.30.13's default menu binds Quit to `terminate:` (`macos/menu.rs`), and its delegate implements `applicationWillTerminate` and nothing that can refuse. So no close request reaches `logic`. The viewer leaves that default menu on. It needs a Mac to confirm. If it can't be fixed in this PR, the README's "Work is never lost without the person being asked first" needs the exception.

**5. nit (sure). With the file gone from the disk, the way the question names is incomplete.** It says "Save As… keeps them in a file", and nothing at all where there is no dialog. The plain Save there is refused with the overwrite choice, the same as `Moved`. Ran: the refusal is `HeadMoved`. By reading: that its Overwrite then works without a dialog.

## Your six

1. **No unasked close or replace:** held on X11 for visible, minimised and covered windows, and for a second close under the question. Open on 4. By reading: saves and dialogs block the frame, so a close waits for them; an evaluation doesn't affect the check. Not driven: closing during an evaluation.
2. **True when asked:** 2 and 3. The lane's row for a missing folder, file or wrong document passes.
3. **The way named works:** after another writer's save, both ways work under the question, with no file dialog on the machine (row green). Never saved with no dialog: names no way, seen on the binary. Over a fork, Save works, but see 1.
4. **Cancel:** held. With a Boolean tool open, the whole screen is the same after Cancel and after Escape (row green); the lane's rows cover the name, the chooser and a field's text. Not driven: tool picks already made, the camera, ×. By reading, unsure: holding Escape down may close the other windows on the key's repeat.
5. **Read first:** a damaged file asks nothing, and yes opens what was read. That is what causes 1.
6. **`Leaving`:** I found no state that can't be left. A later door replaces an earlier one, and Cancel then drops both. `Closing` has no way back, and needs none unless the system ignores the close.

## My two edited rows

- `a_fork_another_window_made_keeps_nothing`: still red for my reason. It fails when `history.look()` is taken out.
- `a_file_another_writer_saved_keeps_nothing_before_a_save_finds_out`: **no longer red for its reason alone.** With the version read taken out of `look_at_the_file`, it stays green, because the other writer's node is also a fork. `closing_over_another_writers_file_asks` is the same. Both fail only with both reads out. The version read is still covered: without it, three of the lane's rows and two of mine fail. So nothing is unguarded.
- The second Cancel in `cancel_keeps_the_name_typed_for_a_new_document` is right: the form now stands under the question with its own Cancel.

## Style

Exercised: Q1, Q3, Q4, Q5.
- `history.rs:195,198` (likely): `kept` (a count) and `held` (the nodes) both record what the store holds, and `reopen_reaches` now walks its own parent and child maps beside the arena's. If `held` is the truth, `kept` may be able to go.
- `loss.rs:113` (sure): the array, `flatten`, `collect` and `join` put together at most two sentences; a `match` on `keeping` says it.
- `session.rs:4158` (sure): "Taken before what the answer decides" is a rule for callers that nothing enforces. `kept()` read without a look is the bug this change fixes, so a leaving could take its answer from the look itself.

**Ran:** the `leaving`, `web_files` and floating-window rows at the default tolerance; the native binary under Xvfb. **Not run:** whole suites, clippy, 1e-6 and 1e-12, a wasm page of this head, Wayland, macOS, Windows.

**Tests:** `ux/ask-before-replacing-reviewer-tests` at **9e46461091**, one commit on f7c304411e. Five new rows: 3 red (named above), 2 green (`each_way_the_question_names_keeps_the_work`, `no_leaves_the_screen_as_it_was`).
