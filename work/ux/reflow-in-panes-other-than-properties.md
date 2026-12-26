---
id: reflow-in-panes-other-than-properties
kind: issue
title: a status or note arriving in the View, Create or Graph pane moves rows under the pointer; only Properties is held
status: open
opened: 2026-12-13
priority: P2
cost: M
---


## Finding

From the FULL review of PR 9033 (`ux/editing`). `pane::hold` holds the
Properties pane alone (`ViewerBehavior::properties_ui` reserves and settles
it): a block above the pointer that arrives or leaves there moves no row
under the pointer on any frame. The other panes draw into their own scroll
areas (`ViewerBehavior::pane_ui`, `app.rs`) with no hold:

- the View pane (`pane::view`), whose notes and per-body lines come and go
  with the picture;
- the Create pane (`pane::create`), whose form notes ("placing … again
  shares its source: name it") arrive under the person's click;
- the Graph pane's strip.

Not swept for which of them actually reflow under a pointer; that sweep is
the first step. Wanted: the same criterion as Properties — while the pointer
is in a pane, no row under it moves on any frame when something arrives or
leaves — reusing `pane::hold` (its blocks are keyed, not tied to the
Properties pane, but its state is one per context and would need a key per
pane).

## Evidence: a closing tool form (PR 9146)

Found while driving `small-chrome-after-commit`. On `die_tool` at
1280×800, `Combine bodies` → `Boolean tool…` → a pick → `Commit
boolean` (the pointer at y=340): the form closes, the tool buttons below
it move up, and `Pattern tool…` lands at y=350, under a pointer that has
not moved. It is drawn hovered, and a quick second click would hit it.
The arriving-and-leaving block here is the open tool's form, so the
criterion above should cover a form that closes as well as a note that
arrives.

## Evidence: the toolbar's product entry (PR 9272)

The toolbar says the document's product beside `checks:`
(`frame::product_entry`). Its width follows what it says: undoing `Add to
the product` turns `product: Extrude 1` into the longer "product: none"
sentence, and what stands to its right moves under a resting pointer. It
is drawn no wider than that sentence, so the move is bounded, but the
toolbar has no hold. The criterion above should cover it too.

## Evidence: an offer opening in the Variables pane (PR 10092)

At 1280×800, a name the document does not hold is typed in a variable's
own row, with the pointer resting on that row. The offer to create it opens
above the list and the row moves up from y = 764 to y = 724, under a
pointer that has not moved, since the pane grows upward. The reason that
now stands under the row moves it as well.

## Evidence: the Checks window's requirements (`ux/requirement-broken`)

The Checks window lists each requirement that does not hold above the
findings (`ViewerApp::checks_window`, `app.rs`). A clearance's answer is
certified at rest, so it arrives after the edit's own landing: a row
leaves or changes height, and every finding under it moves while the
pointer rests on the window. The findings already did this among
themselves, as the at-rest check's answers arrive. The window is no pane
and has no hold; the criterion above should cover it too.

## Read 2026-12-26 (nothing run)

How far is `pane::hold` from serving a second pane? Its rules read nothing of
the Properties pane, but `load` and `store` keep one `Hold` in egui's data
under one constant id (`HOLD`, "properties_hold"), and `block`, `reserved`
and `settle` all go through it (`crates/viewer/src/pane/hold.rs`). In the
app `reserved` and `settle` are called in `pane/properties.rs` alone; the
calls in `pane/status.rs` are its tests. `reserved` runs before a pane's blocks and
`settle` after them, so the key has to be known to every `block` between.

Of the evidence above, two are beyond a key per pane: the toolbar's product
entry moves along a line, and the module says that the hold takes up a change
in height, "never a move along a line"; and a form that closes under the
press is a change of what is edited, on which the hold gives its room back.
