(second look, PR 10425)

Read: `5954f317aa` to `4be3f7e6d2` (its viewer part to `50167bad24`; the merge of main on top only by its file list). **The drag hole is closed, and my rows from the first look all pass. One should-fix is new: an earlier run can be held for good.** Then three nits.
Tests: `ux/review-checks-off-the-window-tests-2` @ `e041df6335`, on `4be3f7e6d2`: 2 rows, both red there.

## New findings

**1. should-fix, sure. `PickCache::building` can count an answer that never comes, and the run is then held for good.** `pickcache.rs:415`, `:429`.
- Scenario: δ moved away and back during one build (or the shown bodies changed and changed back). Three requests for one run: the second is replaced, which takes one off the count. The worker then answers the first and the third with ONE answer (`evalseam.rs:1624`), which takes off one more. One is left.
- `builds(run)` then stays true, so once a later run replaces it, `Drawn::coming` keeps that run and its evaluation until another document is opened. Each such run adds one, so "at most two" in the README does not hold. No wrong picture comes of it.
- Row `review_no_index_is_expected_once_the_seam_is_at_rest`, real `ThreadIndexer`. The other rows cannot see it: their fake index seam never answers two requests at once.
- Likely cure (not tried): on an answer, drop every entry of that run unless the attempt outstanding is of it.

**2. nit, sure. The badge can count what its window no longer lists, for up to 0.25 s.** `app/drawn.rs:224`.
- When the checks are in and the coincidence door (or a clearance) is still out, `read` takes the new rows, but the badge keeps the old words until the wait is long.
- Row `review_the_badge_goes_with_the_rows_while_the_door_is_out`: the overlapping block is deleted; badge "1 warning, 4 cautions", warnings in the window 0. Taking the badge's counts whenever `run.checked()` would cure it, at the price of a brief ", more pending".

**3. nit, likely (read only). A scene that is refused is taken as drawn from the next frame.** `app.rs:1903`. `draw_nothing` clears `Drawn`, then `index_to_draw` puts the same index back and `scene_of` stops the rebuild. So `drawn.key()` names an index over an empty picture, where `scene_key` stayed `None`.

**4. nit, sure. The PR body is behind the code.** It still names `take_superseded` and `checks_of_the_picture`. Its claim 3 (no earlier run's counts beside a newer picture) is now false by design, for up to 0.25 s.

## Your questions

**1. Closed: yes.** Same app, threads and machine as before (opt-level 1, idle, one pass each). Pictures of 120 frames:

| | every frame | one extra move at frame 40 | an extra move at every 5th frame |
|---|---|---|---|
| apart | 119 | 118 (was 40) | 96 |
| one overlap | 118 | 117 (was 40) | 96 |
| one failed copy | 119 | 118 (was 40) | 96 |

- The 24 pictures missing in the last column match its 24 extra moves: one lost each, none after it. Each picture is one run behind the pointer, so not the very last move. In that last pass I also checked the end: the newest run was drawn and nothing was pending.
- Longest frame 4.9 ms. The badge never read pending. Runs longer than a frame are still the filed case.

**2. Lost or run twice: no, by reading, and the lane's seam rows passed 10 of 10 with 4 busy loops beside them.** A job put between the worker's last look and its answer is found by its own ring; spare rings find nothing. A cancel goes with the job's own token, wherever the job lies. On quit the token is cancelled first, so a job taken in that gap stops early; the index worker has no token and may build once more, unwaited for. One cost, not a fault: a request for the picture just finished, put before the answer is polled, is built again.

**3. Disagree: only as in 2 and 3 above.** Body, marks, preview and callouts read one run; picks answer only where the landed index is the one drawn. My storm row (undo, redo, Escape, cancel, new document) and the slid-copy row pass, and so did the X, Y, X row when I read it for its cases (left to the lane's run). An edit that refuses starts no run. After an undo whose run is cancelled, the undone run is drawn, under the canceled state.

**4. Grey: yes, at every edit, but for one frame here, and the press survives.** Real app, two overlapping blocks: type a value, then press "Assert a negative Gap…" with the field still focused, which commits the edit. The act was grey for 1 frame, and with the button held 1, 2, 3, 5 or 8 frames it was enabled again well before release. I did not confirm that its tool opened. Where the checks outlast the press, I expect it to be lost (not run); on main the act vanished instead. Nothing moves in the lane's row, and the "before the last change" line comes under the rows, so it only lengthens the window.

**5. My rows: they still hold what they were for.**
- Unchanged: the drag beside a failed copy, the window against its badge, the slid copy, the cancelled edit.
- Product badge: now read off the drawn value AND the painted text, which is stricter.
- Storm: the bound is now on runs held, at most 3 and 0 at rest. It lost its check that the badge has gone over to the landed run's words, and nothing replaced it there.
- The two `eval_seam` rows moved into the module with a held build: better against timing, but `ThreadIndexer` itself is no longer driven through an overtaken build.

## Not done
The full suites (left to the lane), GPU pictures, wasm, clippy, and main's own changes in the merge.
