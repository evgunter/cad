---
id: the-properties-pane-edits-a-tool-and-a-node-at-once
kind: issue
title: the Properties pane holds the open tool's editor and the selected node's editable values at once, so a mate and a part are both open for editing
status: closed
opened: 2026-12-18
priority: P1
cost: M
pr: 9782
branch: ux/ev-one-editor
closed: 2026-12-23
---


## Finding

Ev, in chat (2026-12-18), with the placement editor open on a mate: "it
looks like it's possible to have a mate and a part open in that pane
for editing at the same time. it should only allow one thing".

`properties_ui` (`pane/properties.rs` 81) draws the open tool first
(`open_tool_ui`, `pane/create.rs` 1227: the Place tool's mate rows
among them), then the selection's own edit surface below it
(`edit_surface_ui`: the selected node's slot rows, its profile editor,
or a placement's rows and mates). The Place tool's picks move the
selection, so picking a face of the elbow to seat a mate also puts the
elbow's radii, live and editable, under the mate rows. `Tools` already
holds one tool at a time (`tools.rs` 685); the node's values are not a
tool, so nothing closes them.

## Is this a design question?

Yes. The inspector's order, "the open tool first, then the selection,
its acts, its own values", was approved by Ev on 2026-12-11
(DESIGN-FORK-LOG, PR 8950), so drawing only one editor changes ratified
text and lands as an `[ev]` PR.

## Shapes

1. While a tool is open, the selection's values are drawn read-only
   (or folded under its name, one line), with a door that closes the
   tool and edits the node.
2. Editing a value of the selection closes the open tool first, as
   opening another tool does, after its held draft is landed or
   dropped with a word.
3. The open tool takes the pane: the selection's section is not drawn
   until the tool closes, its name kept in the tool's own lines where
   a pick names it.

Whatever the shape, which one thing is being edited should be plain at
a glance (the same concern as `clicking-in-a-mate-row-does-not-focus-it`
inside the editor).

## Design

Weighed by two designers in three rounds. They agree on everything but
one line, below. The rule is the viewer README's paragraph "The
Properties pane edits one thing at a time", and the decision document is
PR 9782's body.

**The cause.** A click in the picture or the graph is read twice: by the
open tool as a pick, and by the pane as "edit this". `tools.rs` already
argues that two tools may not both read one click. The pane is a second
reader that the argument never counted.

**The orchestrator's call.** Whether a healthy selected node keeps a line
under the open tool (its name, "ok" and an **Edit** button), and whether
closing the Place tool shows the placement or the last thing clicked.
The two designers crossed twice on this pair and both called it easy to
change. Taken: no line, and the selection stands. With those two
together, closing the tool already puts the last thing clicked in the
pane in one press, so the button would repeat the close button.

**Rejected.**
- The selection's values drawn read-only under the tool. Two sets of
  similar rows, one of them dead, and the reader works out which.
- Both live, and touching a value closes the tool. That is what Ev
  reported, and a stray click into a field drops the picks.
- A pick that does not move the selection. The node selected before the
  tool opened would still be live beneath it.
- Closing the tool when something else is clicked. A tool cannot tell a
  wrong pick from a wish to leave, and G6 has a graph click seat a pick.
- Parking a tool and resuming it. It can be added later on top of this if
  use shows the need.

**Build notes.** Read from the code by the designers, not driven.
- `Drafts::on_face_open` is not in `Tools`, so the profile-on-a-face form
  and a tool can both be open and both read one click. It becomes a
  `ToolKind`.
- `sync_profile_edit` and `pane::hold::settle` read the selection. They
  read the new value.
- `Tools::open` and `Tools::open_placement` drop a placement editor's held
  draft without a word, and a tool's pick drops a held profile draft. One
  leaving rule covers both, and the close button's hover says beforehand
  what goes.
- `SessionOp::selects_what_it_makes` is false for a boolean, a pattern, a
  blend, a projection and an assertion, against the README's "A create
  gesture commits the node". It has to be true for "a commit selects what
  it made".
- The Place tool's way out reads **Cancel** though its landed mates stay.
  **Close** is truer.
- A failure's offer that opens an editor leaves the tool by the same
  leaving rule.

## Closed

PR 9782, as Ev approved it (2026-12-22). `tools::Edited` is the one value the
pane matches on: the open tool, or with none open what is selected; a selected
node that failed is drawn whole under the tool. What an open tool holds is
answered by `Tools::leaving_loses` for each way out of it (`tools::Way`), said
on the hover of each control that leaves and again once it is gone, the boolean
tool waiting behind the placement editor among it.

Filed: `a-press-that-lands-a-typed-number-misses-the-button-under-it`.
