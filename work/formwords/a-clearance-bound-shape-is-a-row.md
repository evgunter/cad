---
id: a-clearance-bound-shape-is-a-row
kind: issue
title: A clearance's bound shape is a row on the requirement, not the create button's choice
status: closed
opened: 2026-11-03
priority: P2
cost: M
branch: formwords/bound-shape-is-a-row
closed: 2026-12-06
pr: 8454
---


Ev on `[ev]` PR 6406 (2026-11-03): "i'd also lean editable row, but this seems very easy to change, so do whatever". The create rule in `crates/viewer/README.md` now says the shape is a row on the requirement, and that the create gesture inserts "at least".

Today the clearance form asks for the shape (`ClearanceBoundChoice` in `crates/viewer/src/pane/create.rs`). The section "The seated tools whose values have a home" describes that, and so does #6414's `SlotId::ClearanceBound` rows.

The build:
- one Clearance button that inserts `AtLeast 0`;
- a shape choice row on the requirement, which rewrites the claim's bounds through an edit door and keeps the ends it can (Low keeps Low, a band gains a High);
- deleting the form's shape choice;
- updating that section.

Changing the shape changes which slots exist, so the door must say what happens to a slot read by a formula when its end goes away.
(FORMS orchestrator)

Moved from FORMS to FORMWORDS on 2026-11-20, by `git mv`, when FORMS merged into FORMWORDS: FORMS held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one FORMWORDS carries.

## Evidence: the shape choice is now the assertion form's one bound choice (OFFER, 2026-11-22)

`ClearanceBoundChoice` is now `combine::BoundChoice`, which the assertion form (`assertion_claim_rows` in `crates/viewer/src/pane/create.rs`) offers for every measure. For a `Gap` or `Distance` value it chooses the relation (`BoundChoice::relation`), and the commit is withheld for a band. Making the shape a row would now also have to say where a value claim's relation is edited.

## Closed

PR 8454 builds the row, and the row belongs to every assertion. `DocEdit::SetBoundShape` keeps the ends both shapes hold and writes a gained end at `0`. On a value claim it sets the relation and refuses a band.

The assertion form has no bound choice: it inserts at least, or at most for a lead from a failing `Gap`. The requirement's `bound_shape_row` pushes `SessionOp::SetBoundShape`.

When a dropped end read a formula, the edit applies and says so with `Maintenance::BoundDropped`, naming the variables the end read. Those variables stay, and undo restores the end. This follows the bundle door's `ValueDropped` and VR7's `AnonymousVarRemoved`.
