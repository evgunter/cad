---
id: editing-a-datum-says-it-changed-under-the-editor
kind: issue
title: typing a datum's offset reports 'Place: Datum 1 changed under the editor; it loaded the bundle again', as if someone else had changed it
status: closed
opened: 2026-12-13
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---


## Finding

Driven (exploratory drive 2): a box, its top face picked, `New plane`,
then the datum's `slide along z value` field:

```text
clickat 1060 697
key A ctrl
type "5 mm"
key Enter
```

The datum moves as asked, and the status line reads

> Place: "Datum 1" changed under the editor; it loaded the bundle again

(`PlacementEvent::Reloaded`, `crates/viewer/src/placement.rs:1733`).
The author's own edit is told as a change from elsewhere, in the
editor's internal words ("bundle"), naming a "Place" the author never
opened. It reads like a conflict or a lost edit.

## Fix

An edit made through Properties does not raise the placement editor's
reload notice (the editor is not open, or the change is the author's);
where a real outside change does reload it, say what changed.

## Closed (2026-12-23)

PR 9997. Typing the number no longer raised it on main; undoing and redoing it
did. A reload that loses nothing is not said, and one that loses a draft is.
