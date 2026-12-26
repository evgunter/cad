---
id: set-expression-is-still-slot-addressed
kind: issue
title: SetExpression still edits a slot's expansion at an ExprPath, where spec §1 and Q8 address a defined variable; Python has no door for it
status: open
opened: 2026-10-07
priority: P2
cost: M
---

`docs/INTENT-LITERALS-SPEC.md` §1 ("Edits") gives the final shape as
`SetExpression { var: VarRef, path, formula }`, editing a defined
variable's definition, with the slot-addressed `ExprPath` kept as a
diagnosis address; §10 Q8 recommends it and §11 accepts every
recommendation. Neither PR C's list (§4) nor PR D's (§5) carries it,
and after D the arm is still `DocEdit::SetExpression { path: ExprPath,
expr: Formula }` (`crates/editor-core/src/edit.rs`), applied through
`Doc::expansion_along` to the slot's anonymous definition — so an edit
"at a path" re-addresses a slot, not a variable, and a named defined
variable's definition is edited only through `DefineVar`.

Found by the D lane checking §1's final shapes against the tree; not
D's to change (no §5 row, and the edit's wire spelling is a format
change of its own).

## Merged from `the-expression-path-edit-cannot-refuse-as-prose` (2026-12-24)

Python has no `DocEdit.set_expression` door. The panic that blocked it is fixed: `EditError::PathOffTree` reads as a sentence (PR 3108). The door is mechanical now, but its address is what this row changes, so bind it in the shape this row settles. It needs the `path_off_tree` and `dimension` refusal rows, and `DocEdit::SetExpression` leaves `MEMBERS_NOT_BOUND` in `crates/pncad-py/tests/test_binding_census.py`.
