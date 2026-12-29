---
id: a-slot-unit-op-records-a-step-that-changes-nothing
kind: issue
title: SetSlotUnit records an undo step for the unit already standing, and panics on an empty list of slots
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Read from the code and not run.

`DocSession::set_slot_unit` (`crates/viewer/src/session.rs:4338`) commits
through `commit_action`, which does not ask `DocSession::writes_nothing`
(`session.rs:7199`). A `SetSlotUnit` naming the unit that a slot already has
therefore records a history entry, and submits a run, for a document that did
not change. `SetVariableUnit` goes through `commit_written` and records none.
The comment on `writes_nothing` states the rule for "every door that writes a
panel field's value or its notation".

The Properties pane does not reach this: `widgets::doors_list` ignores a click
on the unit shown (`crates/viewer/src/widgets.rs:3653`). A caller of the API
does.

The same door panics on `SetSlotUnit { slots: vec![], .. }`: the action applies
no edit, and `DocSession::stage_run` (`session.rs:8324`) meets that with
`unreachable!("an action commits at least one edit")`. `slots` is a public `Vec`
that nothing refuses empty.

A fix drops the edits that `writes_nothing` answers for, as
`variable_text_edits` does, and records nothing when none is left. `SetParam`
edits need care: that rule cannot see a change of unit in one
(`work/ux/a-slot-retyped-in-another-unit-keeps-the-old-one.md`), so settle that
row first.

## Read 2026-12-26 (nothing run)

Is the order with `a-slot-retyped-in-another-unit-keeps-the-old-one` needed? Less than the
row says. `props::slot_unit_edit` (`crates/viewer/src/props.rs`) writes a `SetVarUnit`, and not a
`SetParam`, wherever the slot reads a typed value (`Doc::is_typed_value`), and `writes_nothing`
compares units in its `SetVarUnit` arm. So the repeated unit is already seen there.
A `SetParam` comes only for a slot that `slot_literal` admits and that holds no typed value of its
own, which is likely only the constant zero.
Both faults still stand: `set_slot_unit` goes to `commit_action` unfiltered, and `stage_run` still
has the `unreachable!`.
Next step: filter the edits by `writes_nothing` in `set_slot_unit` and return
`OpOutcome::default()` when none is left, which covers the empty list too. Check the constant-zero
arm by a row: a unit given to a bare `0` must still be written.
