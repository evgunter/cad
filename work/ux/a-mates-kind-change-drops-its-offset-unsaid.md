---
id: a-mates-kind-change-drops-its-offset-unsaid
kind: issue
title: changing a mate's kind drops the offset typed on it, and the row does not say so
status: closed
opened: 2026-12-22
closed: 2026-12-22
pr: 9792
---


## Finding

In the placement editor, `Change::ChooseKind` (`crates/viewer/src/placement.rs:3781`) builds
the row afresh: it carries over what the new kind reads and says what it
let go of the seats, but the row's offset and sense are the new kind's
own. For a plane mate with an offset of 2 mm, changing to axis hides the
offset field, and changing back shows it empty: the 2 mm is gone with
nothing said. Undo restores it once the change has landed, and
"Discard pending changes" while it is held.

Found by the sweep for `changing-a-mates-kind-empties-its-seats-unsaid`.

## To settle

Whether the offset should survive between the two kinds that have one
(a plane and a frame, where it means the same distance along the
outward normal), and whether a kind without one should say it dropped
it, in the sentence the row already has for its picks
(`PlacementEditor::let_go`).

## Closed

The row keeps the sense and the offset it was given, and each kind that
has one reads it (`MateRow::flip`, `MateRow::offset`). Under a kind with
no offset the row says the one it was given is not used
(`PlacementEditor::unused_offset`), and it stands again under a plane or
a frame while the editor is open.
