---
id: the-operand-slot-door-cannot-write-a-read-through-a-role
kind: issue
title: The operand slot door cannot write a read's role (a frame's xy at a plane slot), nor change a body seat's index count
status: open
priority: P1
opened: 2026-12-06
cost: M
---


`DocEdit::SetParam` with a `SlotValue::Read` on `SlotId::Operand` clears the seat's role before it lowers the read (`crates/editor-core/src/edit.rs:7885`), and `SlotValue::Read` carries an `Operand` with no role. A plane slot (a split's `OperandSlot::Tool`, a mirror's `OperandSlot::Plane`) therefore cannot be re-pointed at a datum's or a `Frame` variable's `xy` plane: the frame is lowered at the seat's kind `Plane` and refused by kind (`SlotVarKind`), though the insert (`SessionOp::AddSplit` / `AddMirror` with `ToolPlane`) writes exactly that read with its role.

The viewer's re-pick tool (`combine::RepickTool`, lowered by `DocSession::repicked`, `crates/viewer/src/session.rs:4452`) drops the role `tool_plane` returns, and the tool dry-runs that write at the pick (`RepickTool::feed`, `combine::repick_write`), so it says that refusal for a datum pick, while a face or a `Plane` variable re-picks. Closing this is a door change: let the slot door's operand write carry the seat's role (or a `SlotValue` that does), then have `repick_write` (which `repicked` and the dry run share) carry the role through; the tool then admits the pick by the same dry run.

The same door keeps a body seat's indices (`BodyRead::at`) when it re-points the read, and the only door that writes one is `DocEdit::SetStructuralParam` on an index the seat already has (`set_slot`, `crates/editor-core/src/edit.rs`). So the viewer's re-pick writes a member read (`xs[i]`) over a seat of the same rank, the read and each index together in one step, but cannot change a seat's rank: a plain body over a member seat, or a member over a plain seat, keeps the old indices and is refused at the write. A seat-role-and-indices write on the operand door would close both.

- 2026-12-23 — P1, unbanded until now: a design page marks this as *Not
  yet*, and in the GUI, a split's or mirror's plane cannot be re-picked
  onto a datum, though it can be placed on one.
