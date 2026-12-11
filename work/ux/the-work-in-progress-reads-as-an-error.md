---
id: the-work-in-progress-reads-as-an-error
kind: issue
title: a feature made one click ago turns the toolbar red as unused, and the toolbar fills with Add-to-the-product buttons
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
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

## The design question

Whether "unused" is a finding at all for the newest leaf of the
recipe, or a quiet state of it; and whether a single-body document's
only body is the product without being added. Plausible: the newest
leaf is never "unused" (it is what you are working on); a lone body
is the product by default; "unused" stays for a node that something
used to read and now does not. Anything that stays should be advisory
in tone and carry a sentence saying what the product is.
