**Branch:** `ux/as-it-settles-window`, from `origin/ux/as-it-settles-schedule` (PR 10701, in review: merge it forward as it moves, and main once it has landed). **Rows:** the window's half of `work/ux/a-cheap-result-waits-for-the-slow-one-beside-it.md` (P1), and `work/ux/a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame.md` (P1), which is measured again at the end.

Typing a depth on an extrude, while a three-second subtract beside it still runs, shows nothing until the subtract has ended. The kernel can now hand out each node's result as it settles (PR 10701: `evaluate_seen`, `Underway`, `Owed`). The window still takes a run whole. This unit makes the window do what its page says.

**The rules are decided. Read them first:** `crates/viewer/GUI-DESIGN.md`, GQ2 and GQ6 (Ev approved the text in PR 10449). How two designers got there, and what each surface says meanwhile, is in `design/beside/` on this branch: `B1.md` (sections 3 and 4) and `round-2.md` are the ones to have beside you; `A2.md` to `B3.md` hold the corrections. In one line each:

1. Every answer in the window (a body, a node's status, a measurement, a check, the product) is about the document as it stands, or says that it is still being worked out. It waits for what it reads and for nothing else.
2. While a node's body is being worked out again, or waits for one that is, its place shows the last body that the node finished: a picture of triangles, faded and captioned once it has been out of date for a glance (0.2 s). It blocks the ray, and a click refuses, naming the node. Once nothing computes the new one, or where there never was a body, the inputs are drawn, as today.
3. A tool does not take what stands in for a running node.

## The seam with the other lane

`ux/as-it-settles-kept` (session `session_013mPGJ6HUPUUWDVKDiGCttV`) owns what is inside the evaluator's worker: a store of results for each document, `parallel` on, a thread pool of its own, what an edit starts, adopts or lets finish. You own what `EvalService` hands out while a run goes on, `DocSession`'s landing, and everything drawn or said. Neither waits for the other: against 1b alone an edit still starts after the slow operation has ended, and with its store it does not. Agree with it by message, today, on two things, and tell me what you agreed: the shape in which a run in progress comes out of the seam, and how you learn that an **older version** of a node has finished with a body worth drawing.

## Send me a page before you build

- **What the session holds** in place of a landed run, and what "is the session busy?" turns into. About 44 lines of `crates/viewer/src` call `.current()`, which refuses while anything is owed: group them by what each reads.
- **What becomes unnecessary and goes.** `rows_pair`, `graph_doc`, `Names::{Landed, Seeded, Abstain}`, `names_ahead_of_the_picture` and the kept verdicts exist because the window shows two documents at once. A window that gains a state for each of them beside the old one has gone the wrong way: if the diff only adds, say why.
- **The pick index** is dropped and built whole, so one slow tessellation holds up every body. The rule holds there too. Say what a settled body costs to reach the screen beside a large one, by a measurement, and whether building the index body by body belongs here or on a row.
- **The frame.** Bodies land one at a time now: say how many times a run of 600 nodes re-lands, and what keeps that from costing 600 frames' work on the window's thread.
- **The cut into PRs.** I expect two: first the readers, each naming what it reads, with nothing that a person can see changed; then the picture. **Main may at no point show a finished part as its inputs on every edit**, so drawing as things settle and the faded last body land together.

## Tests and pictures

- Through the real app, with an operation that the test holds back: the extrude beside it is drawn, picked and measured; the graph marks the held node as running and its readers as waiting; the check that reads the product says pending; a click on the faded body refuses by name; Cancel draws the inputs.
- The browser's inline evaluator has no second thread. Say what it does, and keep its rows green.
- Nothing may flicker: a fast edit (50 ms) looks as it does now. Assert it on the frames' content, not on the time.
- Pictures of each state, before and after, at 2x. Look at them before you report.
- Measure the drag's table again (the row has it) and the typed value's (the P1's), in release, before and after.

Mark in `GUI-DESIGN.md` and the README what is then still *Not yet*, and nothing that is done. Each PR gets two full reviews; list the claims to break.
