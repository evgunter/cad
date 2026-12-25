---
id: a-second-face-pick-before-a-run-latches-the-first-unjudged
kind: issue
title: two faces picked before a run answers can leave a curved one held as the face drawn on
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by reading the code; not reproduced by running.

**What is wrong.** `OnFaceTool::pick` (`crates/viewer/src/onface.rs:134`)
latches a picked face, keeps what was held in `before`, and marks the new
face `unjudged`. It does not look at whether the face it saves in `before`
was itself still unjudged. `OnFaceTool::reconcile` (line 248) judges only
the face held now. If that one is curved it puts `before` back and leaves
`unjudged` false, so the restored face is never judged.
`OnFaceTool::latch_trace` (line 211) restores `before` the same way.

**The state that shows it.** The profile-on-a-face tool is open and an edit
has left a run owed that `DocSession::name_run` abstains for
(`crates/viewer/src/session.rs:2049`), so `ViewerApp::survive_tools` passes
the tool no evaluation. The earlier picture is still drawn and can be
picked. Pick a curved wall, then a second curved wall. When the run lands,
the second is let go and the first is held as the face drawn on, though the
module says that a curved face is let go at the next reading of a run.
Picking a curved wall, then a flat face, and pressing the button that
traces the flat face puts the curved wall back too.

`Tools::feed_drawn` (`crates/viewer/src/tools.rs:2086`) also feeds every
`SessionOp::Select` of a frame with no reconcile between them.

**A fix.** In `pick`, where `unjudged` is already set, keep the `before`
held already in place of the unjudged face. That makes a second pick drop
an unjudged flat face as the one to go back to; keeping both would need
each held face to carry its own judged mark.

**Not checked.** What the panel and the commit say of the curved face once
it is held: a refusal there would make this a confusing form and not a
wrong profile.
