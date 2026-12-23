---
id: edit-placement-opens-its-form-out-of-view
kind: issue
title: pressing edit placement low in Properties opens the form above the pane's top, and puts another button under the pointer
status: open
opened: 2026-12-23
priority: P2
---

## Finding

From the review of PR 9819, and the same on main (7f9639f55). Measured
there in the real app, by the pointer of
`a_pick_on_the_copy_offers_its_placement_editor`
(`crates/viewer/src/app.rs`) left resting where it pressed: with the
startup plate's top picked, `edit placement` is pressed at y = 405. On
each of the next four frames

- no line of the form that opened is painted: neither `Place: editing…`
  nor `into:` is in view, so nothing the person can see says that a tool
  opened;
- `Take out of the product` is under the pointer, and `edit placement`
  has moved to y = 487. A double click would take the body out of the
  product. In PR 9819's review the button there was `Add to the
  product`.

The form is drawn at the top of the pane (`ViewerBehavior::properties_ui`)
and the rows below it are scrolled, not left where they were
(`crates/viewer/src/pane/hold.rs`).

`a-repick-form-opens-at-the-panes-top` holds the same question for the
re-pick form, whose rows move but whose form is in view. Where a form
opened from a row belongs is one answer for both.
