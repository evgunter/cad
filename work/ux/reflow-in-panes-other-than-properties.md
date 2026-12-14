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
