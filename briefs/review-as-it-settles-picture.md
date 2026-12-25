# Review: each result is drawn when it is in, and a body being worked out keeps its last picture (`ux/as-it-settles-picture`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/as-it-settles-window.md`, and the rules it carries out: `crates/viewer/GUI-DESIGN.md`, GQ2 and GQ6, whose text Ev approved in PR 10449. The PR and its head are in your prompt.

**What it is for.** The window took a run whole, so nothing that an edit made was drawn until the slowest operation had ended. Now a run lands as far as it has got, once a frame. A node whose body is still being worked out shows the last body that it finished, as a picture: faded and named once it has been out of date for 0.2 s, in the ray's way, and refusing a click by name.

**Where to look.** All of it is `crates/viewer/src`: `session.rs` (`show_part_way`, `run_for`, `whole_run`, `run_so_far`, `forward_from`), `generation.rs`, `evalseam.rs`, `nodes.rs` (`Waits`), `pickindex.rs` (`held`), `pickcache.rs`, `app/drawn.rs`, `gpu.rs`, `scene.rs`, `pane/captions.rs`, `pane/create.rs`, `pane/graph.rs`, `pane/viewport.rs`.

## Claims to try to break

Beside the ones in the PR's body. **Drive the app for each, and look at the pictures.** Say of each: held or broken, and how you tried.

1. **Nothing is drawn or said of the wrong document.** A result and what it is read against are of one document at every frame: a pick made on the older run and used after a landing, a selection carried across part of a run, a caption, a measurement, a check, a name in a refusal. Edit while a run goes on, then undo, redo, cancel, edit again, delete the node that is running, delete what it reads, open another file.
2. **A held picture is only a picture.** Find a door that takes it for a body: a tool's operand, the marquee, zoom to fit, hide and show, the graph's click, export, the product, a snap, the keyboard.
3. **It ends by itself, and is never left behind.** After a failure, a cancel, a budget, an undo to a document without the node, a copy or a member that is gone, a body whose space moved while it was held: does it stand where the document says, or where it was?
4. **Nothing flickers and nothing moves under a resting pointer.** Compare frames, and not times: an edit of 20, 100, 250 and 1,000 ms; a drag whose run is a little longer than a frame; the moment that a held body is replaced; a node that shows its inputs for one frame between two pictures. Read `pane/hold.rs`.
5. **A tool refuses what stands in for a running node**, and says which node it waits for, in the words of a label. With the inputs drawn as well as with a picture. Afterwards the same click works.
6. **What waits says what it waits for.** Every greyed control and pending answer names a node that the document has, and clears when that node is in, with no other event. Look for one that waits for the whole run and needs one node, and for one that waits for ever.
7. **The budget holds.** Bodies are priced as they come. Can the picture of part of a run pass the budget, or end at another δ than the whole run landed at once would?
8. **The window's thread.** What a landing costs, 600 nodes landing one at a time, a large body landing beside many small ones, against main. The drag's table in the body: take one of its rows again.
9. **The browser's evaluator answers whole**, and nothing that a run on the way needs is needed there.

## What I would like your judgement on

- Whether the words and the fading read well to somebody who has never seen it: what the captions say, how many appear at once over a document of many bodies, what they cover.
- What this change should have made unnecessary and did not take away: two readings of "which run", two marks of a landing, a kept answer beside a live one.
- Which states of the session cannot be told apart by its type, and should be.
