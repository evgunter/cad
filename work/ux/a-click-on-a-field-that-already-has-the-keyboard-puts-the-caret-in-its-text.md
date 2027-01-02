---
id: a-click-on-a-field-that-already-has-the-keyboard-puts-the-caret-in-its-text
kind: issue
title: a click on a value field the chrome has just given the keyboard (a new Extrude's distance, a new variable's value) puts the caret inside the text, so what is typed is inserted: 20 becomes 2030 mm, unsaid
status: closed
opened: 2026-12-24
closed: 2027-01-02
pr: 12520
branch: ux/caret-select-on-click
priority: P1
cost: M
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

Where the chrome hands a value field the keyboard itself
(`widgets::type_over`, `crates/viewer/src/widgets.rs:2189`), the text
is selected and typing replaces it. But the first thing a person does
with a field they mean to change is click it, and a click on a field that
already has the keyboard does not select: the edit is already open
(`edit.seed` is set), so `value_field_ops` skips its `select_all`
(`widgets.rs:2101-2112`) and egui puts the caret where the pointer
landed. What is typed is inserted into the old text.

Two instances, both reached by the most ordinary steps:

- **A new Extrude's distance.** After a closed profile,
  `click "Add"`, `click "Extrude"`, `settle`: `focus` reads
  `Some("3 mm")`. Then `click "3 mm"`, `type "20 mm"`, `key Enter`
  leaves `3 m20 mmm` in the field and the red line '"m20" is not a
  unit: a length is written in mm, cm, m or in'. Typing without the
  click gives `20 mm`.
- **A new variable's value, silently wrong.** Typing `length` over that
  distance and pressing **Create variable** puts the cursor in the new
  variable's value (README: "makes it at zero and puts the cursor in its
  value"). Then `click "20" 0`, `type "30"`, `key Enter`: the
  Variables pane reads `length = 2030`, the standoff is 2.03 m long,
  and the scale bar jumps to 200 mm. The value is a valid number, so
  nothing refuses it and nothing is said.

The closed row `the-placement-editors-fields-take-no-bare-number-and-do-not-select-on-a-click`
says "a click selects the old text" on an extrude's distance; that holds
only when the field did not already have the keyboard.

Filed at P1: it is the commonest gesture on the two fields a first part
goes through, and in the second case it builds a wrong part with no word.
A click on a field whose edit the chrome opened, with nothing typed yet,
could select the text as a first click does (the `typed_in` test already
tells the two apart).

Filed by the daily UX drive.

## Closed

The first click in a value field's edit now selects all of its text,
whoever opened the edit, until something is typed or the edit has had a
click or a drag (`widgets::click_selects`, kept on `OpenEdit` in
`value_field_ops`). The δ field follows the same rule. Driven again with
the steps above: the distance reads `20 mm` and the variable `30`.
