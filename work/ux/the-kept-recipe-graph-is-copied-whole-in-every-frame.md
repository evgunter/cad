---
id: the-kept-recipe-graph-is-copied-whole-in-every-frame
kind: issue
title: The kept recipe graph is copied whole, and its layout input rebuilt, in every frame
status: open
opened: 2026-12-25
priority: P3
---

The recipe graph is built once for each landing (`DocSession::undressed_graph`),
and each frame takes a copy of all of it to dress its rows: the boxes, and also
the arrows, readers and spaces, which no frame changes. The pane then builds
`RecipeGraph::layout_input` again and compares it with the one laid out
(`crates/viewer/src/pane/graph.rs`, `draw_graph`), though it depends on the kept
graph alone.

At 200 blocks, 601 rows, the copy is 0.13 ms a frame and the layout input
0.02 ms (release, median of 8 runs of 200; 0.34 and 0.05 ms at the most).

**To do, if a document grows to where it counts:** hold what no frame changes,
with the layout input, behind one `Arc` in the graph, and copy the boxes alone.

Found by the review of PR 11133.

## Read 2026-12-26 (nothing run)

Still so: `DocSession`'s dressed graph is `self.undressed_graph().wearing(built)`
(`crates/viewer/src/session.rs`), and `RecipeGraph::layout_input`
(`crates/viewer/src/graph.rs`) is worked out anew at each call. What it reads
is `reads`, `at` and the number of `boxes` alone, with one constant `BOX` for
every size, so it can sit beside the parts no frame changes, as the repair
above has it.
