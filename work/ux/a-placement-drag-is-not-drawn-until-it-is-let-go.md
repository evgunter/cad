---
id: a-placement-drag-is-not-drawn-until-it-is-let-go
kind: issue
title: dragging a slide or a spin in the placement editor moves the number and not the picture, until it is let go
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

The placement editor's slides, spins and offsets are drawn by the value
field that every other value has (`placement_number`,
`crates/viewer/src/pane/create.rs`), and can be dragged. The drag moves the
number in the field, and the draft takes it at the release: the copy jumps
there once, in one step. On a slot (an extrude's distance, a copy's slide in
the Properties pane) the picture follows the pointer.

The number is held beside the draft (`PlacementFields::dragged`,
`crates/viewer/src/drafts.rs`). A draft that took each frame of the drag
would offer each to the document, so a drag would land as many steps.

## What would close it

The drag is drawn as the slot's is, by a scratch document or by the draft's
held picture, and still lands as one step at the release.

## Band

P3: a drag here did nothing before, and the number is shown as it moves.
