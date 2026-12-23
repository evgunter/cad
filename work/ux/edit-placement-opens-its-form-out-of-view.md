---
id: edit-placement-opens-its-form-out-of-view
kind: issue
title: pressing edit placement low in Properties opens the form above the pane's top, and puts another button under the pointer
status: closed
opened: 2026-12-23
priority: P2
closed: 2026-12-23
pr: 9782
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

**The first half does not reproduce on main at 53596a168**, which has
PR 9782: with a tool open, the pane shows only that tool. The steps, in
the app's test harness on the startup plate: pick the plate's top face,
rest the pointer on `edit placement` (y = 423), press, and leave the
pointer there.

- On each of the next five frames `Place: editing…` is painted at y = 260
  and `into:` at y = 293, in view. PR 9989's
  `a_tool_opens_where_the_person_can_see_it` holds this.
- The second half stands in part. `edit placement` is gone from under the
  pointer and the label `slide along z =` is there. `Take out of the
  product` is not, since that row is not drawn while the tool is open.
  What a double click does there is not measured.

What follows is main before PR 9782.

The form is drawn at the top of the pane (`ViewerBehavior::properties_ui`)
and the rows below it are scrolled, not left where they were
(`crates/viewer/src/pane/hold.rs`).

`a-repick-form-opens-at-the-panes-top` holds the same question for the
re-pick form, whose rows move but whose form is in view. Where a form
opened from a row belongs is one answer for both.

## Closed (2026-12-23)

Both halves are fixed. The form is in view on every frame after the press
(PR 9782, held by PR 9989's `a_tool_opens_where_the_person_can_see_it`). A
double click on the button opens the editor and does nothing more (PR 9782,
held by `a_double_click_on_a_tools_door_in_the_pane_only_opens_it` in
`crates/viewer/tests/one_editor.rs`), so nothing that comes to stand under
the pointer takes the second press.
