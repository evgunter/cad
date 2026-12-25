# Review: the recipe graph is kept between frames (`ux/graph-kept`)

Read `briefs/review-common.md` first. The PR and its head are in your prompt. It is stacked on PR 10950; review only what it adds.

**What it is for.** In a document of 200 blocks (601 nodes), a frame of a drag took about 37 ms on the window's thread, against 27 before PR 10950. A good part of both is main's: the recipe graph's rows are built again in every frame, and the copy index of each landed document is worked out in the frame. Here the graph is kept while what it reads is the same, and the evaluator's thread works out the copy index. **Nothing that a person sees may change, at any moment.**

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **The kept graph is what would be built now, in every frame.** List what the graph's drawing reads, from the code and not from the PR's list, and say what makes each a new build. Among the things to look for: the landed run and each part of it (PR 10950 lands a run in parts), the busy, faded, canceling and failed marks, a mark that moves with time, selection and what follows from it, hover, the node in an open editor, a drag's preview, show and hide, names and labels, units, theme, scale, font size, the window's width, the graph's zoom and scroll, folded groups, a tour's or a check's highlight, another document opened, undo and redo.
2. **A key that is too wide is a fault too**: a key that changes in each frame of a drag keeps nothing. Count the builds in a drag of one block, in a drag of the view, in a resting window and in a hover over the graph.
3. **The copy index that the evaluator's thread works out is of the document that it lands with.** Two edits in quick succession, a run that is given up, a cancel, a document replaced while a run is on its way. Who works it out where no run lands (an empty document, the browser build with no threads)?
4. **The figures are as the body says**, at 200 blocks and at 5: the drag's median and longest frame, and a typed edit's. A small document may not get slower.
5. **Nothing moves under a resting pointer**, and a press on a kept row does what a press on a fresh one does: the click, the menu, the keyboard's focus, a drag that starts on it, the accessibility tree.

## What I would like your judgement on

- Whether the graph is kept at the right seam: what is built (rows and their layout) against what is painted.
- Whether one key can say what several kept views in `session.rs` and `app/` each say for themselves now.
