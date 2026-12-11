---
id: the-work-in-progress-reads-as-an-error
kind: issue
title: checks are loud - a feature made one click ago turns the toolbar red as unused, and the toolbar fills with Add-to-the-product buttons
status: dispatched
opened: 2026-12-10
priority: P1
cost: M
branch: ux/quiet-chrome
---

## Finding

Driven: `New…` → `Add feature` → `New profile`. The toolbar at once
reads **checks: 1 finding(s)** in the actionable (red) tone; the Checks
window says

> check unused: "Profile 1" (ddfbd2edd222): used by nothing: not the
> product, not an assertion, and nothing reads it — Recourse: use it,
> or delete it

(`crates/editor-core/src/checks.rs:778`). Every step of a normal build
keeps it red: after `Extrude` the finding moves to the extrude, after
the fillet to the fillet. The toolbar also gains an
`Add "Extrude 1" (a0b97e2cfa80) to the product` button per unused body
(`crates/viewer/src/recourse.rs:354`); with two bodies the toolbar
wraps to a second line (and moves the viewport, see
`the-viewport-moves-under-the-pointer`).

To a new user, the document is in error from the first click, and the
fix offered is a concept ("the product") nothing has introduced.

## Ev's ruling (in chat, 2026-12-10)

"Unused" stays a finding, but a **quiet warning**, not something that
looks like an error. More generally, most checks should not be
visually prominent: they should be available, and whether any check
is flagging anything should be visible at a glance, but not loudly.

## What that asks

- The checks badge is always present in one quiet form (a small
  count, advisory tone) rather than appearing red; red is for a node
  that failed to evaluate.
- Each check carries a severity, and "unused" is the lowest.
- The `Add … to the product` recourse lives in the Checks window and
  on the node's own Properties rows, not as a toolbar button per
  unused body (which is also what wraps the toolbar,
  `the-viewport-moves-under-the-pointer`).
