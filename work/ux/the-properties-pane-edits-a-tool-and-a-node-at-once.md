---
id: the-properties-pane-edits-a-tool-and-a-node-at-once
kind: issue
title: the Properties pane holds the open tool's editor and the selected node's editable values at once, so a mate and a part are both open for editing
status: review
opened: 2026-12-18
priority: P1
cost: M
pr: 9782
branch: ux/ev-one-editor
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
