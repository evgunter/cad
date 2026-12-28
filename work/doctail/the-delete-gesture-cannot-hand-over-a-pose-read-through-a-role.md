---
id: the-delete-gesture-cannot-hand-over-a-pose-read-through-a-role
kind: issue
title: The delete gesture refuses where a reader takes a pose through a role: the seat's rewrite carries no role
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: doctail/slot-role
closed: 2026-12-26
pr: 11540
---

Found building the draft's document tests (PR 10322). A chamfered block is
drafted with its pull read as the normal of a plane on the chamfer's body,
`RoleRead(plane, "normal")`, which is how the guide writes a pull.
Deleting the chamfer by the gesture (`continuation::splice`) plans the
draft's `pull` seat as `SetParam { value: SlotValue::Read(plane) }`, and
the edit door refuses it: `SlotVarKind`, a plane found where a heading is
expected. Nothing is deleted.

`SlotValue` (`crates/editor-core/src/edit.rs`) carries an `Operand` and no
role, so the rewrite of a seat read through a role drops the role. A
mirror whose plane is read through a role fails alike (measured). By
inspection a split's does too; that one was not run.

`work/pydoor/python-sets-a-pose-slot-by-no-posedef.md` meets the same lack
from Python, where such a read cannot be written after the insert.

**Done when** the gesture deletes that chamfer and the draft's pull reads
the same normal on the block.

## Closed

By PR 11540. A seat that the gesture rewrites keeps the role that it is
read through, and a member lands at a body seat.
