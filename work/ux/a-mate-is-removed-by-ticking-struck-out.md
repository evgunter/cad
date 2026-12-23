---
id: a-mate-is-removed-by-ticking-struck-out
kind: issue
title: a mate row in the placement editor is removed by ticking a 'struck out' checkbox, not by a remove button
status: closed
opened: 2026-12-18
priority: P1
cost: E
branch: ux/mate-rows
pr: 9792
closed: 2026-12-23
---


## Finding

Ev, in chat (2026-12-18), on the placement editor: "why a struck out
checkbox instead of just being deleted? any good reason for this?", and
on the answer: add a row for a plain remove control.

In the placement editor (`pane/create.rs`, the mate rows loop, about
line 1418) each mate row's second line carries
`ui.checkbox(&mut struck, "struck out")`, which calls
`PlacementEditor::strike(at, struck)` (`placement.rs` 3201,
`Change::Strike` at about 3338). Ticking it is in effect a delete: the
struck row is left out of the bundle the draft commits (the filter at
about `placement.rs` 3046), so once the draft lands the row is gone and
the rows below it renumber. Undo brings it back like any other edit.
A struck row that has not landed yet (the rest of the draft held) can
be unticked.

A checkbox labelled "struck out" does not read as remove. The
Properties pane already offers the same act as a button,
`REMOVE_CONSTRAINT` ("remove", `pane/properties.rs` 49), which opens
this editor with that mate already struck.

## What to keep

- Removal stays a change to the live draft, as every other edit is: one
  undo step, the freed values measured where the copy stands, and a
  struck row still restorable while the draft is held. Only the control
  changes.
- The "strike the N that read <space>" change (`strike_reading`,
  `placement.rs` 3070) strikes rows the same way; its rows read the
  same as a row removed by hand.

## The fix

Replace the checkbox with a button that reads like the Properties
pane's (`remove`). While the struck row is still drawn (the draft is
held, or the change has not landed), show the row as removed (dimmed
or struck through) with a button that puts it back, in place of the
remove button. No test or script names the `"struck out"` label today
(grep over `crates/viewer`), so nothing else moves.

## Is this a design question?

No. The removal semantics come from `docs/DESIGN-FORK-LOG.md` row 232
(2026-11-01, `work/placing/mate-tool-commits-one-mate.md`), which an
orchestrator decided with no `[ev]` PR: a mate row keeps a one-click
remove, and the Properties pane's remove opens the editor with the row
struck. Neither it nor row 261 (Ev's approval on PR 6600, which speaks
of a "strike button") chose a checkbox over a button. The control's
form is recorded only in `crates/viewer/README.md` (the placement
section, "with it struck out"), which is the implementation record and
not ratified design. This is a UI change only and needs no sign-off.

Later the same evening Ev was "not sure it's even editing mate 1,
instead of the old plane mate mate 2 which is struck out but not
actually gone": a struck row stays listed, numbered and focusable while
the draft is held. Drawn as removed, with its controls gone but the
put-back button, it would not be mistaken for a live row (focus is
`clicking-in-a-mate-row-does-not-focus-it`).
