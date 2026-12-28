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
