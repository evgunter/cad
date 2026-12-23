# ux/unrelated-edits: an edit costs what it changes

Read `briefs/lane-common.md` first. Branch: `ux/unrelated-edits`, from up-to-date main. One row: `work/ux/an-expensive-operation-makes-unrelated-actions-slow.md` (**P0**, reported by Ev). Read it in full. This is the program's most urgent unit; everything else waits for it.

The report: a document holds an expensive operation, such as a boolean, which **finished long ago**. Then any other action, such as an extrude of a separate profile, still takes a long time.

## 1. Measure, and send me the table before you build anything

Release build, nothing else building. Drive the real app (`crates/viewer/examples/drive.rs`), since the cost may be anywhere between the click and the picture. Take a document with one slow boolean, and a separate rectangle whose extrude is the edit. Do it for three kinds of slow boolean (curved faces that cross; many members; one whose result has many faces) and, as the control, the same document without the boolean.

- Per stage, on which thread, and whether the window is frozen during it: the evaluation, and which nodes in it were recomputed and not reused; the gather; each of the checks at rest; `product_in_world`; the coincidence door; the clearances; the pick index; the meshes and their upload; the first frame.
- For the edits: an extrude of the separate profile, a value typed on it, a drag of that value, a rename, an undo, and adding a second profile.
- The same edits with the boolean still running (causes 1 and 2 in the row).

Say what the expensive node still pays for on each. Read from the source, the first suspect is that a landing gathers the whole product and runs `run_checks_at_rest_on` over all of it on the window's own thread (`DocSession::land`, `crates/viewer/src/session.rs`); that is a guess, and the table decides. Report it to me with `send_message` as soon as you have it, and what you mean to do. Then go on without waiting, unless what you mean to do is a design choice.

## 2. What done looks like

- An edit that no expensive node reads shows its result about as fast as in the document without that node, once the expensive node has finished: within a frame or two of the control, and nothing freezes.
- While the expensive node still runs: the work that has finished is not thrown away by an edit, and a cheap result is drawn before the slow one, *or* you tell me why that is a unit of its own, with its numbers. The row says that this half is not the report.
- The answers do not change: every finding, badge, name and picture is the same as from nothing. Compare them over the documents in the tests.

## Rules that will bear on the fix

- What is reused is reused because what it reads has not changed, by content, and never because an edit "looks unrelated". `Evaluation`'s keys and `editor-core/src/kept.rs` are the two such places; look for where a new kept answer belongs before you add a third.
- An answer about the whole product (do any two bodies touch) can change by adding a body. What pairs were asked before and gave what is reusable; the whole answer is not.
- The kernel's checks at rest are the `atrest` and `embedgate` programs' ground. If the cost is a check itself, and not that it is asked again, write it on their slate with your numbers and tell me.
- Where an answer comes later than the picture, say so as the app does for the coincidence door and the clearances (pending, then settled), and nothing moves when it settles.
- Nothing is added to the code for a guard's sake (DESIGN `[simple.checks]`). Say how a regression would be seen.

Two reviewers will look at this one, since a wrong reuse shows a wrong picture. Name in the PR body, for each answer you reuse, everything it reads.
