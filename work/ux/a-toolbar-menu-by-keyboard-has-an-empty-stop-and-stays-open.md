---
id: a-toolbar-menu-by-keyboard-has-an-empty-stop-and-stays-open
kind: issue
title: A toolbar menu reached by keyboard has a tab stop that is nothing, stays open after Enter picks an entry, and a tool's offer drops the focus
status: open
opened: 2026-12-23
priority: P2
cost: E
---


## Finding

From the FULL review of PR 9994, driven with the viewer's `Driver`; it is
the same on main at 4ec07272. Three things make a tool slow to open and use
by keyboard alone:

- **An empty tab stop heads every toolbar menu.** egui's popup is an
  `Area`, whose background is a widget of its own (`egui` 0.36.1
  `containers/area.rs:507`, the id ending in `"move"`) and takes the
  keyboard before the first entry does. Enter or Space there does nothing.
  `Driver::focused` names a widget by the first text inside its rect, so it
  says `Blend tool…` for this stop too, which read as "Enter on an entry
  does nothing". Enter on the next stop, the entry itself, opens the tool.
- **The menu stays open after Enter picks an entry.** A popup closes on a
  pointer click (`containers/popup.rs:608`, `pointer.any_click()`), and a
  key press on a focused button is none.
- **Taking a tool's offer leaves the keyboard on nothing.** After Enter on
  `Pick Extrude 1 too` the offer is gone, and `Commit boolean` is 36 tabs
  from the top of the window.

Wanted: the first Tab into a menu reaches its first entry, picking an entry
closes the menu whichever way it is picked, and an offer taken hands the
keyboard to the commit it leads to. The doors are
`crates/viewer/src/pane/create.rs`'s `create_bar_ui`, `tool_door` and
`stands_on_row`.

## Met again in an exploratory drive (2026-12-23)

A block with a rounded edge made by keyboard alone (`drive.rs`, main at `0561d22df`) took 96 key
presses, and every edge had to be rounded, because no key picks one edge.
Beside the three things above:

- the menu that stays open is worse for an entry that makes something: after
  Enter on `New profile` the menu still stands over the part, and a second
  Enter makes a second profile;
- Enter in a number field lands the value and leaves the keyboard on nothing
  (`focus` prints `None`), so the next Tab starts again at `New…`. Tab lands
  the value too, and moves on;
- Enter on a number field that Tab has reached does not open it: it drops the
  keyboard, and the number typed next is lost. Typing without Enter works.
