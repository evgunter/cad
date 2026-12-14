---
id: the-properties-pane-offers-what-does-nothing
kind: issue
title: Properties offers acts that produce nothing: Extrude/Revolve on a loopless profile, Discard with nothing pending, no parameters above the loop editor, the node named three times
status: closed
opened: 2026-12-10
priority: P1
cost: E
refs: [the-properties-pane-buries-the-selection]
branch: ux/inspector
closed: 2026-12-14
pr: 9151
---


## Finding

Found by the right-pane designers (2026-12-10), driving a new profile
and an extrude at 1400 × 900:

- A profile with no loops offers `Extrude` and `Revolve` enabled; they
  produce nothing. Their admission should be the one the create menu
  will read (`admits`), so a greyed entry and the selection's button
  cannot disagree.
- `Discard pending changes` (`pane/profile.rs`, `DISCARD`) is drawn
  with nothing pending; `edit_profile_ui` already computes `untouched`.
- "this feature carries no parameters" is drawn above a profile's loop
  editor: the line reads `slot_groups` before `feature_rows_ui` finds
  the profile editor.
- The selected node's name is drawn three times in the first rows
  (`standing_ui`, `label_ui`, `display_ui`).

Each is a plain defect, fixable before the surfaces fork
(`the-properties-pane-buries-the-selection`) lands; that fork's
`EditSurface` value is the structural answer to the third.
