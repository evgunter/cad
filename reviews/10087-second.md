(UX second look, PR 10087) Head 7ec37df520d. No MAJOR. Four should-fix, each with a red test. Findings 2-5 are mostly closed; finding 4 has one hole.

Tests: commit b3940fa063a on `ux/review-10087-tests`, 8 new in `crates/viewer/tests/shortcuts_review.rs`. 4 fail at head (S1-S4), 4 pass. The whole `shortcuts` filter, yours and mine: 35 passed, 4 failed. S1-S3 each first assert a control case, and the controls pass. I ran only those tests and `open_on_selection`'s clicks, not the full suite.

SHOULD-FIX
S1 (sure). A held Ctrl+Z over a moving mouse still runs away. `app/keys.rs:289` `drop_repeats` drops only repeats that touch each other at the front of the queue. A slow frame that collected nine presses with a pointer move between them undoes every step: 3 -> 0, some of it after the key was released. The same presses with a still mouse take 2 steps. This is the first review's pile-up, still open whenever the hand is on the mouse.
  Test: `the_repeats_of_a_slow_frame_are_one_over_a_moving_mouse`.

S2 (sure). Finding 4's hole. Type `37 zz` in the distance field, then click Undo or Delete without pressing Enter. The click enters the text, which is refused, and takes the node, all in one batch. Nothing is said and the text is gone. Cause, from reading: `typed_for` is read per op (`app.rs:2297`), but the refusal is only recorded after the batch (`app.rs:2471`), so `fields_gone` (`app.rs:2417`) sees nothing to report. With Enter pressed first it is said.
  Test: `text_refused_by_the_click_that_takes_its_node_is_said`.

S3 (sure). Ctrl+Z and a click on the Redo it makes live, in one frame: the click neither lands nor is said. Cause, from reading: the undo is performed at the end of its frame, so the click is handed on while the window still shows the grey Redo. `Aim` finds the same toolbar widget and passes it, and egui ignores a click on a disabled button. The doc says a click waits until the window is drawn with the act done; here it is one drawing short. The same click after the undo is drawn lands.
  Test: `a_click_on_the_redo_an_undo_made_live_lands`.

S4 (sure, harness). `Driver::settle` returns with keys still queued. Six Ctrl+Y then a Ctrl+Z: it settles at 3 steps, and the undo lands later. A test that presses several keys in one step and then settles can pass before they are done.
  Test: `settling_empties_the_queue_of_keys`.

1. THE QUEUE
Driven and held: bursts of seven (undo, redo, save, typing, Enter, Backspace, arrow) end the same in one frame as a frame each, 12 seeded rounds. A value drag with Ctrl+S before, inside or after it, a frame per event, is one step at every split.
A whole drag inside one frame does nothing, but that is egui: it happens with no key too.
By reading only: file chooser or question up, focus lost with keys queued, IME, finger taps, scrolls, a double click split by a key.
  Unsure: any `Ime` event counts as typing (`widgets/typing.rs:83`), so an empty preedit could make Redo say that the field holds text.

2. AIM
I clicked every place in the Properties pane with Ctrl+Z, in the same frame and one frame later. The document steps back once and nothing else changes; same-frame drops are always said.
Clicks dropped that a person would expect to land, all said (nits, sure):
  - a click in the field being typed in, behind Ctrl+S: only the focus changed;
  - a middle-button orbit press behind Ctrl+Z: orbiting does not depend on the document.
A losing button (`widgets::arrival`) looks as if it still waits for a held-back click. By reading, not driven.

3. FINDINGS 2-4
2, a hold ends at its field: fixed.
3, Redo with nothing to put back leaves the text and says so: fixed.
4, fixed for text already refused, except S2. An open placement editor with `7 zz` in it, taken away by Ctrl+Z, says once that its changes were discarded, but does not quote the text.
  Nit (likely, by reading): `retain_placement_values` and `retain_placement_offsets` (`drafts.rs:2400`, `2413`) drop refused text silently when only its row goes.

4. FINDING 5, by mutation (each mechanism removed, `shortcuts` run)
Turns a test red: the undoer cleared between frames, `typed`, window focus loss, the Mac release, a field's step count, the double click's body, `drop_repeats`, `Aim.over`, the hold's `begun_in`.
`Aim.widget`: nothing held it. My new `a_click_on_a_button_a_key_moved_is_said` now does (red under the mutation).
Still held by nothing: `begun_in != field` (`keys.rs:415`), a hold carried into another field. I found no way to reach it, since a newly entered field has no undo of its own. Drop it or say why it stays.
Gone from the code: `undecided`, the old `typed` argument, the ModifiersChanged clear and `select_all`'s clear.

Nothing posted to GitHub, and your branch is untouched.
