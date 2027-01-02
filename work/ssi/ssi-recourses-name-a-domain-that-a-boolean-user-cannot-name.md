---
id: ssi-recourses-name-a-domain-that-a-boolean-user-cannot-name
kind: issue
title: Four SSI recourses send the user to a floor scale or a feature extent, which a user of a Boolean cannot name
status: open
opened: 2026-12-26
priority: P3
cost: E
---

In `crates/geom-brep/src/ssi.rs` these recourses name a knob of the SSI
door's caller, and a user of a Boolean has none of them:

- `EXHAUSTIVENESS_RECOURSE` and `CELL_BUDGET_RECOURSE`: a floor scale, a
  feature extent. (`SsiError::as_section` already replaces the second
  one's words for a reader of a section.)
- `STEP_BUDGET_IDEALIZED_RECOURSE` and `TUBE_EXTENT`: a feature extent.

`STEP_SCALE` names the geometry, and need not help: where the diagonal
of the domain searched or a thousandth of the caller's feature extent
capped the step that collapsed, making the surfaces larger need not move
either cap. `SsiError::StepCollapsed` does not carry which rung held the
step, as `SsiError::StepBudget` does (`StepBound`), so its words cannot
tell.

The first two also name a move of the geometry; the other two leave that
user nothing. Which of the four a Boolean can reach was not measured.

Found by PR 11490, which re-worded the scale levers for this reason.
