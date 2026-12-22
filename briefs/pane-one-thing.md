You are a DESIGNER for evgunter/cad, a Rust B-rep CAD kernel with an egui viewer. You are not an orchestrator: ignore CLAUDE.md's orchestrator reading list. Read `CLAUDE.md`, then `docs/prompts/designer.md` in full (it is binding), and keep `docs/prompts/ev-pr.md` in mind. Another designer is weighing the same problem independently; you will not see its report until both are in. You are "Designer LABEL". Never name your model.

## The problem
Ev, using the viewer to mate two tubes with the placement editor open on a mate:
> it looks like it's possible to have a mate and a part open in that pane for editing at the same time. it should only allow one thing

The Properties pane draws the open tool's editor first (`open_tool_ui`, `crates/viewer/src/pane/create.rs`; the Place tool's mate rows among them), then the selected node's own editable values below it (`edit_surface_ui`, `crates/viewer/src/pane/properties.rs`). A tool's picks move the selection. So picking a face of the elbow to seat a mate also puts the elbow's radii, live and editable, under the mate rows. `Tools` already holds one tool at a time; a node's values are not a tool, so nothing closes them.

**What needs deciding:** what "one thing is edited at a time" means in this pane, and what happens to each side when the other is wanted: a tool open with a draft that is held or incomplete, a pick that moves the selection because the tool asked for it, a click in the graph on another node while a tool is open, and a person who wants to change the picked body's value in the middle of a mate.

## What binds
- The pane's order, "the open tool first, then the selection, its acts, its own values", was approved by Ev on 2026-12-11 (PR 8950; `docs/DESIGN-FORK-LOG.md`, `crates/viewer/GUI-DESIGN.md` and `crates/viewer/README.md` hold the text). A change to it is Ev's.
- Nothing moves under a resting pointer (`crates/viewer/src/pane/hold.rs` and its README text), and GUI-DESIGN's G clauses.
- The row is `work/ux/the-properties-pane-edits-a-tool-and-a-node-at-once.md`. Its "Shapes" list is the filer's and nobody has weighed it: do not take it as the set of answers.
- Rows beside it: `clicking-in-a-mate-row-does-not-focus-it` and `a-mates-seats-are-said-not-drawn` in `work/ux/`.

Look at every tool, not only Place: the Boolean, Pattern, Loft, Assertion and profile editors all pick, and some hold a draft.

Read the code; build and run nothing; push nothing; post nothing to GitHub. Report to the orchestrator with `send_message` (session `session_013mPGJ2yV5AtxfWUht8MM1p`), in at most 150 lines, starting "Designer LABEL (pane)". End your turn after sending.
