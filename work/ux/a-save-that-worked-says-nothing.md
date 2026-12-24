---
id: a-save-that-worked-says-nothing
kind: issue
title: A save that worked says nothing, by the button or by its keys
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---

## Finding

Saving over the document's own file changes nothing on screen. Driven with
`crates/viewer/examples/drive.rs`: a document with a file, a loop added,
then `save` to the same path. The dump before the save and the dump after
it are the same, line for line. Only a first save shows, by the file's name
taking the place of `untitled`. A save that is refused does say so.

`Control::Save` pushes `SessionOp::Save` (`ViewerApp::press`,
`crates/viewer/src/app.rs`), and Ctrl+S is the same press. The document's
name carries no mark while there are changes that its file does not hold,
so there is nothing for a save to clear either.

It is met more by the key than by the button, since a press of the key
shows nothing of its own.

## What would close it

The name says whether the file holds what is on screen, so that a save is
seen by the mark going. `app::leave` already answers what a file holds
(`crates/viewer/src/app/leave.rs`), but by reading the disk, which is too
much for every frame. Or the status line says what was written, and where.

## Band

P3: nothing is lost, and whoever doubts it saves again.

## Closed (2026-12-24)

PR 10235. The status line says "saved plate.pncad".
