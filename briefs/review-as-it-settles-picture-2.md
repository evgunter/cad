# Second review: the fixed head of PR 10950, on top of PR 10917 (`ux/as-it-settles-picture`)

You are the first to see the two halves together. Two reviews read an earlier head of this half alone, and it has been reworked since. Read `briefs/review-common.md`, then `briefs/review-as-it-settles-picture.md` for what the change is for and where to look. **Its nine claims are yours again**, on the new head. Read the two earlier reviews (`reviews/10950-a.md` and `reviews/10950-b.md`) only after your own first pass, so that they do not steer it.

## Where the first two did not get

Start here. Each was said to be read only, or not reached.

1. **Doors that could take a held picture for a body:** the marquee, a snap, export and the keyboard. Drive each while a body is held.
2. **The window's thread, in an optimised build** (`--profile` as `crates/viewer/README.md` says), against main: 600 nodes landing one at a time, a large body landing beside many small ones, one drag row of the body's table. A frame past 16 ms is a finding with its cause.
3. **Frames, not times:** edits whose run takes 20, 100, 250 and 1,000 ms, and a drag whose run is a little longer than a frame. Look for a picture that goes and comes back, a caption that shows for one frame, and anything that moves under a pointer at rest.
4. **A body whose space moves while it is held.** Does it stand where the document says?
5. **Cancel, everywhere:** before the run began, in its first node, in its last, twice, and with an edit straight after. All that the edit did not touch stays drawn, and nothing waits for a run that has stopped.
6. **The browser**, whose evaluator answers whole: build for wasm, and say what a person there sees that differs.

## What the two halves owe each other

7. **What needs no work comes first.** PR 10917 hands out what it holds before anything is worked out. Edit one node of a document with twenty bodies: the other nineteen are drawn in the frame of the edit, unmarked, and stay so after a cancel.
8. **Undo and redo inside the last three runs are drawn at once**, with nothing faded on the way.
9. **No wait on a lock that the caller holds.** The window calls into the run (cancel, a new edit, close, opening another file) at any moment, the evaluator's callbacks included.

## The document at random

The lane has a row that draws random acts over random documents, with each node quick or held. Run it with other seeds and longer sequences than the committed ones, and say how many. Then read what it asks after each act: name one wrong thing that a person could see and that it would let through, and try to make the app do it.

## Your judgement

Beside what the first brief asks: is there one place that says what is drawn for a node (its body, a picture of its last one, its inputs, nothing), or several that must agree?
