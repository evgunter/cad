---
id: undo-is-grey-over-a-held-placement-draft
kind: issue
title: Undo is greyed while the placement editor holds a change, in a file opened without its history
status: closed
opened: 2026-12-22
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---
## Finding

The toolbar's Undo asks `Refusal::nothing_to_step`
(`crates/viewer/src/session/refuse.rs:1089`, called at
`crates/viewer/src/app.rs:2862`), which reads the document's history
alone. Undo takes back a held placement draft before it steps the
history (`crates/viewer/src/app.rs:1936`), but in a file with nothing to
step back to the button is grey, so the person cannot reach it.

Seen: a file copied without the history folder beside it, opened; the
placement editor opened on a mated copy; the plane mate of two flat faces
made an axis mate, which is held. Undo does nothing. The same
`SessionOp::Undo` performed without the button puts the plane mate back.
"Discard pending changes" is the way back meanwhile. A file opened with
its history has a step to undo, so its button works.

`a-door-refused-draft-has-three-stale-behaviours` records the same for
the profile editor's draft; one fix serves both.

Found by the review of PR 9792.

## Fix

The button offers Undo wherever `SessionOp::Undo` would do something:
an open editor's held draft, or the history. A test clicks the button
over a held draft in a document with an empty history.

## Closed (2026-12-23)

PR 9997. Undo is live wherever it would do something: over a held placement or
outline, or where the history has a step. One reader answers for both editors.
