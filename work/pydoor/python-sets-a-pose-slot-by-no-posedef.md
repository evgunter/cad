---
id: python-sets-a-pose-slot-by-no-posedef
kind: issue
title: Python's DocEdit.set_param takes no PoseDef at a pose slot, so a split's tool or a draft's plane moves only to a pose already named
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-26
pr: 11540
---

A node's constructor takes a `PoseDef` or a `RoleRead` at a pose seat and
the edit door mints the pose there (`Node.split`, `Node.mirror`,
`Node.draft`). `DocEdit.set_param` at the same slot takes a `NodeId`, a
`Var` or a formula (`SlotValueArg`, `crates/pncad-py/src/py/doc.rs`), and
raises `TypeError` for a `PoseDef`. So from Python:

- a split's `tool`, a mirror's `plane` and a draft's `neutral` and `pull`
  move only to a pose the document already holds, and only once it has a
  name, since a variable with no name has one reader;
- a read through a role (a plane's normal as a draft's pull) cannot be
  written afterwards at all. That half is the kernel's too: `SlotValue`
  (`crates/editor-core/src/edit.rs`) carries an `Operand` and no role.

Found giving Python a draft
(`crates/pncad-py/tests/test_draft.py`,
`test_the_plane_and_the_pull_are_slots`).

## Closed

By PR 11540. `DocEdit.set_param` takes a `PoseDef`, a `RoleRead`, a
`PickRead` and a member `xs[i]`. Names at a selection slot are
`python-sets-a-selection-slot-by-no-names`.
