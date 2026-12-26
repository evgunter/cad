---
id: the-placement-editor-waits-on-a-run-that-stopped-for-good
kind: issue
title: The placement editor holds a change until the picture answers the document, which a run out of its member budget never gives
status: open
opened: 2026-12-24
---

Found driving PR 10479's scene. In a document whose run runs out of its
member budget, open a copy's placement editor and choose "a new space".
The panel says "pending, not in the document: the change waits for the
picture to answer the document: the copy is drawn where it would stand",
and the change is never offered: the run has stopped, and no picture is on
its way until a count is lowered. Everything that the edit reads has
settled, and the session takes the same edit when it is asked directly
(`crates/viewer/tests/review_10479.rs`).

The cause is `self.session.busy()` in `crates/viewer/src/pane/create.rs`
(the placement tool's "Each change is offered as it is made"), which is
true of a run that stopped as it is of one still going. A draft is derived
against the landed pair, and what it needs of that pair is the nodes that
it reads. Ev's rule in PR 10449 is that each answer appears as soon as what
it reads is worked out, so the editor should ask whether those nodes
stand as the committed document has them, and not whether the whole run
has landed. That is the per-node state that the store of results
(`work/doctail/evaluation-has-no-resident-cache.md`) gives the viewer.

## Read 2026-12-26 (nothing run)

**The cause named above is gone, for the change in the row.**

- The tool in `crates/viewer/src/pane/create.rs` no longer asks
  `session.busy()`. It asks `DocSession::run_for_draft`
  (`crates/viewer/src/session.rs`), which waits only for the nodes that
  `PlacementEditor::reads` names.
- A run that ran out of its budget now lands with what it has
  (`DocSession::land_part_way`, `Reach::Stopped`), at the document's own
  generation; `a_run_that_stopped_is_drawn_and_leaves_nothing_pending`
  (`crates/viewer/src/app.rs`) asserts that for both ways of stopping. So a
  draft whose nodes settled before the stop is likely offered. No test found
  opens the placement editor over such a run.

**One part still waits on the whole run.** `DocSession::relating` answers
`None` while `busy()`, and `relating_shown` then shows the last answer as not
to be pressed. `busy()` stays true of a stopped run, so the acts that relate a
draft's bodies between two spaces are never pressable there.

Next step: a test of "a new space" over a stopped run, and `relating` asked by
the nodes it reads. If `relating` gets a row of its own, this one can close on
that test.

## Second read 2026-12-26 (nothing run)

**Not done.** `DocSession::relating` still answers `None` while `busy()`, and
`relating_shown` (which the placement tool in `pane/create.rs` draws) then
gives the last answer as not to be pressed. `busy()` needs `run.is_whole()`,
so it stays true of a `Reach::Stopped` run: that part of the editor still asks
for the whole run and not for the nodes that it reads. The draft itself does
ask by node (`run_for_draft`).
A test does open the editor over a stopped run, which the read above missed:
`the_app_takes_what_does_not_read_the_row_and_says_what_it_could_not_try`
(`tests/review_10479.rs`) presses "a new space" on a copy that reads the row
that ran out, and gets "this could not be tried". Left: the same press on a
copy that settled, seen taken in the app, and `relating`.
